// One worker at a time. A hidden tab revokes the job's right to attach.
// Reopening while it drains queues fresh work instead of reusing stale output.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum Recovery {
    #[default]
    Idle,
    Preparing,
    Cancelled,
    Restart,
    Failed,
}

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Completion {
    Bind,
    Discard,
    StartFresh,
}

impl Recovery {
    pub fn request(&mut self) -> bool {
        match self {
            Self::Idle => {
                *self = Self::Preparing;
                true
            }
            Self::Cancelled => {
                *self = Self::Restart;
                false
            }
            _ => false,
        }
    }

    pub fn hide(&mut self) {
        if matches!(self, Self::Preparing | Self::Restart) {
            *self = Self::Cancelled;
        }
    }

    pub fn complete(&mut self, visible: bool) -> Completion {
        match std::mem::take(self) {
            Self::Preparing if visible => Completion::Bind,
            Self::Restart if visible => Completion::StartFresh,
            _ => Completion::Discard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_and_only_binds_visible_result() {
        let mut r = Recovery::Idle;
        assert!(r.request());
        assert!(!r.request());
        assert_eq!(r.complete(true), Completion::Bind);
        assert!(r.request());
        assert_eq!(r.complete(false), Completion::Discard);
        assert!(!Recovery::Failed.request());
    }

    #[test]
    fn tab_reentry_never_reuses_cancelled_work() {
        let mut r = Recovery::Idle;
        assert!(r.request());
        r.hide();
        assert!(!r.request());
        assert_eq!(r.complete(true), Completion::StartFresh);
        assert!(r.request());
        r.hide();
        assert!(!r.request());
        r.hide();
        assert_eq!(r.complete(false), Completion::Discard);
        assert_eq!(r, Recovery::Idle);
    }
}
