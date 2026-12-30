//! One ordered owner for placement edits. Display requests may be superseded,
//! but an accepted edit must finish before another view can read its result.
#[cfg(test)]
mod tests;
use crate::spatial::{
    layout::{Layout, Point},
    placements::Store,
    scene::{Measured, Plane, Rect, Scene},
};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
};

pub enum Intent {
    Display,
    Move(String, f32, f32),
    TogglePin(String),
    Reflow,
}
struct Job {
    generation: u64,
    plane: Arc<Plane>,
    intent: Intent,
}
enum Message {
    Request(Job),
    Delay,
    Clear,
    Stop,
}
pub struct Pipeline {
    tx: mpsc::Sender<Message>,
    generation: Arc<AtomicU64>,
}
pub struct Runner {
    rx: mpsc::Receiver<Message>,
    latest: Arc<AtomicU64>,
}
pub struct Published {
    pub generation: u64,
    pub plane: Arc<Plane>,
    pub scene: Scene,
    pub notice: String,
}
pub fn channel() -> (Pipeline, Runner) {
    let (tx, rx) = mpsc::channel();
    let generation = Arc::new(AtomicU64::new(0));
    (
        Pipeline {
            tx,
            generation: generation.clone(),
        },
        Runner {
            rx,
            latest: generation,
        },
    )
}
impl Pipeline {
    pub fn delay_for_smoke(&self) {
        let _ = self.tx.send(Message::Delay);
    }
    pub fn request(&self, plane: Arc<Plane>, intent: Intent) -> Result<u64, String> {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.tx
            .send(Message::Request(Job {
                generation,
                plane,
                intent,
            }))
            .map_err(|_| "Layout worker stopped".to_string())?;
        Ok(generation)
    }
    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let _ = self.tx.send(Message::Clear);
    }
    pub fn shutdown_handle(&self) -> impl FnOnce() + use<> {
        let tx = self.tx.clone();
        let generation = self.generation.clone();
        move || {
            generation.fetch_add(1, Ordering::SeqCst);
            let _ = tx.send(Message::Stop);
        }
    }
}

#[derive(Default)]
struct State {
    measurements: crate::spatial::spatial_node::Measurements,
    scope: Option<(u64, Option<String>)>,
    store: Store,
    warning: String,
}
impl State {
    fn process(
        &mut self,
        dir: &Option<PathBuf>,
        job: Job,
        stale: impl Fn() -> bool,
    ) -> Option<Published> {
        let Job {
            generation,
            plane,
            intent,
        } = job;
        let edit = !matches!(intent, Intent::Display);
        let canceled = || !edit && stale();
        if canceled() {
            return None;
        }
        let scope = (plane.session, plane.vault.clone());
        if self.scope.as_ref() != Some(&scope) {
            self.warning.clear();
            self.measurements = Default::default();
            self.store = Store::open(dir.clone(), plane.vault.as_deref()).unwrap_or_else(|_| {
                self.warning = "Saved positions unavailable. Using session layout".into();
                Store::default()
            });
            self.scope = Some(scope);
        }
        let mut next = if plane.layers.is_empty() {
            self.store.view(&plane.view).clone()
        } else {
            let mut combined = Layout::new();
            for b in &plane.blocks {
                let key = plane.layers.get(b.layer)?;
                if let Some(p) = self.store.view(key).get(&b.id) {
                    combined.insert(b.id.clone(), *p);
                }
            }
            combined
        };
        let measured = Measured::new(&plane, &mut self.measurements, &canceled)?;
        let mut notice = String::new();
        let changed = match intent {
            Intent::Display => false,
            Intent::Reflow => {
                next.retain(|_, p| p.pinned);
                true
            }
            Intent::TogglePin(id) => {
                if let Some(p) = next.get_mut(&id) {
                    p.pinned = !p.pinned;
                    true
                } else {
                    false
                }
            }
            Intent::Move(id, dx, dy) => {
                if move_note(&plane, &measured.sizes, &mut next, &id, dx, dy) {
                    true
                } else {
                    notice = "Unpin or choose a clear space".into();
                    false
                }
            }
        };
        // Read guides from existing upper planes without writing those positions
        // into the active layer's placement store.
        let mut input = next.clone();
        if plane.layers.is_empty() {
            for (_, parent, key, _) in &plane.hints.guides {
                if let Some(p) = self.store.view(key).get(parent) {
                    input.insert(parent.clone(), *p);
                }
            }
        }
        let mut scene = Scene::build(&plane, measured, input, canceled)?;
        if plane.layers.is_empty() {
            for (_, parent, _, _) in &plane.hints.guides {
                scene.layout.remove(parent);
            }
        }
        if canceled() {
            return None;
        }
        // An enlarged note can overlap another pin. The temporary repair is
        // visible, but unrelated edits must never replace the original pin.
        let mut saved = scene.layout.clone();
        for (id, p) in next {
            if p.pinned && saved.get(&id) != Some(&p) {
                notice =
                    "Overlapping pins. Unpin a conflicting note to resolve its position".into();
                saved.insert(id, p);
            }
        }
        if plane.layers.is_empty() {
            *self.store.view(&plane.view) = saved;
        } else {
            for b in &plane.blocks {
                if let Some(p) = saved.remove(&b.id) {
                    self.store
                        .view(&plane.layers[b.layer])
                        .insert(b.id.clone(), p);
                }
            }
        }
        if changed && self.store.save().is_err() {
            self.warning = "Could not save local positions".into();
        }
        if !self.warning.is_empty() {
            notice.clone_from(&self.warning);
        }
        Some(Published {
            generation,
            plane,
            scene,
            notice,
        })
    }
}

fn move_note(
    plane: &Plane,
    size: &[Point],
    layout: &mut Layout,
    id: &str,
    dx: f32,
    dy: f32,
) -> bool {
    let Some(i) = plane.blocks.iter().position(|b| b.id == id) else {
        return false;
    };
    let Some(p) = layout.get(id) else {
        return false;
    };
    if p.pinned {
        return false;
    }
    let center = [p.center[0] + dx, p.center[1] + dy];
    let target = Rect::centered(center, size[i]);
    if plane.blocks.iter().enumerate().any(|(j, b)| {
        i != j
            && b.layer == plane.blocks[i].layer
            && layout.get(&b.id).is_some_and(|q| {
                target.overlaps(Rect::centered(q.center, size[j]), plane.hints.gap())
            })
    }) {
        return false;
    }
    layout.get_mut(id).unwrap().center = center;
    true
}

impl Runner {
    pub fn run(self, dir: Option<PathBuf>, mut publish: impl FnMut(Published)) {
        let mut state = State::default();
        while let Ok(msg) = self.rx.recv() {
            match msg {
                Message::Delay => std::thread::sleep(std::time::Duration::from_millis(800)),
                Message::Clear => state = State::default(),
                Message::Stop => break,
                Message::Request(job) => {
                    let generation = job.generation;
                    let stale = || self.latest.load(Ordering::SeqCst) != generation;
                    if let Some(result) = state.process(&dir, job, stale) {
                        if !stale() {
                            publish(result);
                        }
                    }
                }
            }
        }
    }
}
