//! Turns presses of the shortcut into recording: hold to talk, or tap to start and tap again to finish.
const TAP: f64 = 0.35; // seconds; a shorter press is a tap

#[derive(Debug, PartialEq)]
pub enum Act {
    Start,
    Finish,
    Cancel,
}

#[derive(Default)]
pub struct Press {
    held_since: Option<f64>,
    hands_free: bool,
}

impl Press {
    pub fn down(&mut self, time: f64) -> Act {
        if std::mem::take(&mut self.hands_free) {
            return Act::Finish;
        }
        self.held_since = Some(time); // also recovers if macOS never told us about the last release
        Act::Start
    }

    pub fn up(&mut self, time: f64) -> Option<Act> {
        let since = self.held_since.take()?;
        self.hands_free = time - since < TAP;
        (!self.hands_free).then_some(Act::Finish)
    }

    /// Another key while ours is down: it is being used for a key combination.
    pub fn other_key(&mut self) -> Option<Act> {
        self.held_since.take().map(|_| Act::Cancel)
    }

    /// Stop whatever is going on. True if something was.
    pub fn reset(&mut self) -> bool {
        let was = std::mem::take(self);
        was.held_since.is_some() || was.hands_free
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold() {
        let mut p = Press::default();
        assert_eq!((p.down(1.0), p.up(3.0)), (Act::Start, Some(Act::Finish)));
        assert_eq!(p.down(4.0), Act::Start);
    }

    #[test]
    fn tap_twice() {
        let mut p = Press::default();
        assert_eq!((p.down(1.0), p.up(1.1)), (Act::Start, None));
        assert_eq!(p.other_key(), None); // typing does not stop hands-free talking
        assert_eq!((p.down(9.0), p.up(9.1)), (Act::Finish, None));
        assert_eq!(p.down(10.0), Act::Start);
    }

    #[test]
    fn combination_and_missed_release() {
        let mut p = Press::default();
        p.down(1.0);
        assert_eq!((p.other_key(), p.up(1.2)), (Some(Act::Cancel), None));
        assert_eq!(p.down(2.0), Act::Start);
        assert_eq!(p.down(5.0), Act::Start);
        assert_eq!(p.up(6.0), Some(Act::Finish));
    }
}
