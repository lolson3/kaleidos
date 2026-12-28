//! Elapsed-time camera velocity, independent of keyboard repeat rate.
use std::time::Instant;
#[derive(Default)]
pub struct Motion {
    held: [bool; 4],
    velocity: [f32; 2],
    last: Option<Instant>,
    pending: [f32; 2],
}
impl Motion {
    pub fn set(&mut self, key: usize, down: bool) -> bool {
        let index = match key {
            0x41 => 0,
            0x44 => 1,
            0x57 => 2,
            0x53 => 3,
            _ => return false,
        };
        if self.held[index] == down {
            return false;
        }
        // Include taps shorter than one rendered frame.
        if let Some(last) = self.last {
            let now = Instant::now();
            let offset = self.integrate(now.duration_since(last).as_secs_f32().min(0.05));
            self.last = Some(now);
            for (value, delta) in self.pending.iter_mut().zip(offset) {
                *value += delta;
            }
        }
        self.held[index] = down;
        if self.last.is_none() && down {
            self.last = Some(Instant::now());
            return true;
        }
        false
    }
    // A short tap can finish before the WebView hands focus to the child.
    pub fn tap(&mut self, key: usize) -> bool {
        if !self.set(key, true) {
            return false;
        }
        self.pending = self.integrate(1. / 60.);
        self.held = [false; 4];
        true
    }
    pub fn tick(&mut self) -> Option<[f32; 2]> {
        let now = Instant::now();
        let dt = now.duration_since(self.last?).as_secs_f32().min(0.05);
        self.last = Some(now);
        let mut delta = self.integrate(dt);
        for (value, extra) in delta.iter_mut().zip(std::mem::take(&mut self.pending)) {
            *value += extra;
        }
        if !self.held.contains(&true) && self.velocity[0].hypot(self.velocity[1]) < 1. {
            return None;
        }
        Some(delta)
    }
    fn integrate(&mut self, dt: f32) -> [f32; 2] {
        let [a, d, w, s] = self.held.map(|k| u8::from(k) as f32);
        let (x, y) = (a - d, w - s);
        let speed = 680. / x.hypot(y).max(1.);
        let tau = if x == 0. && y == 0. { 0.025 } else { 0.035 };
        let gain = 1. - (-dt / tau).exp();
        // Exact integral of velocity approaching a constant target.
        let mut step = [0.; 2];
        for (i, target) in [x * speed, y * speed].into_iter().enumerate() {
            let dv = (target - self.velocity[i]) * gain;
            self.velocity[i] += dv;
            step[i] = target * dt - tau * dv;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rate_independent_and_normalized() {
        let travel = |n, diagonal| {
            let mut m = Motion {
                held: [false, diagonal, true, false],
                ..Default::default()
            };
            let mut length = 0.;
            for _ in 0..n {
                let [x, y] = m.integrate(1. / n as f32);
                length += x.hypot(y);
            }
            length
        };
        assert!((travel(30, false) - travel(144, true)).abs() < 0.01);
    }
    #[test]
    fn handoff_tap_moves_once_and_settles() {
        let mut m = Motion::default();
        assert!(m.tap(0x44));
        assert!(m.tick().unwrap()[0] < 0.);
        m.integrate(0.3);
        assert!(m.tick().is_none());
    }
    #[test]
    fn ramps_and_brakes() {
        let mut m = Motion::default();
        m.set(0x41, true);
        let first = m.integrate(0.016)[0];
        assert!(first > 0. && first < m.integrate(0.016)[0]);
        m.set(0x41, false);
        assert!(m.integrate(0.016)[0] > m.integrate(0.016)[0]);
        for _ in 0..40 {
            m.integrate(0.016);
        }
        assert!(m.tick().is_none());
    }
}
