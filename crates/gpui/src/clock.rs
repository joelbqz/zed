//! The time animations go by: the system's, unless the app has stood the clock still at a
//! moment of its own. An app recording a video does, to draw each frame at exactly the moment
//! it stands for, however long it takes to draw. Animated elements read it, and an app's own
//! animations can too, so they all keep the same time.

use scheduler::Instant;
use std::sync::{
    OnceLock,
    atomic::{AtomicU64, Ordering},
};

/// What `AT` holds while the clock is the system's.
const SYSTEM: u64 = u64::MAX;

/// Where the clock stands, in nanoseconds after `base()`, or `SYSTEM`.
static AT: AtomicU64 = AtomicU64::new(SYSTEM);

fn base() -> Instant {
    static BASE: OnceLock<Instant> = OnceLock::new();
    *BASE.get_or_init(Instant::now)
}

/// The time now: the system's, or where the clock was stood ([`set`]).
pub fn now() -> Instant {
    // The base first, so every moment handed out comes after it, and the clock stands
    // exactly where it's set: a moment before it would stand at the base instead, a little
    // off, by however long it took the system to get from one to the other.
    let base = base();
    match AT.load(Ordering::Acquire) {
        SYSTEM => Instant::now(),
        nanos => base + std::time::Duration::from_nanos(nanos),
    }
}

/// How long it's been since `then`, by [`now`]; zero for a moment yet to come.
pub fn since(then: Instant) -> std::time::Duration {
    now().saturating_duration_since(then)
}

/// Stands the clock at `at` until it's set again, or with `None` gives it back to the system.
/// It can only stand at a moment after it was first read.
pub fn set(at: Option<Instant>) {
    let nanos = match at {
        Some(at) => (at.saturating_duration_since(base()).as_nanos() as u64).min(SYSTEM - 1),
        None => SYSTEM,
    };
    AT.store(nanos, Ordering::Release);
}

/// Whether the clock stands at a moment of the app's own.
pub fn is_set() -> bool {
    AT.load(Ordering::Acquire) != SYSTEM
}

/// How many [`Hold`]s there are.
static HELD: AtomicU64 = AtomicU64::new(0);

/// Work in flight whose result a frame shows: a file being read and parsed in the
/// background, say. While one's held, an app drawing frame by frame on its own clock (a
/// recording) waits for it before drawing the next frame, so the result always shows in the
/// same frame, however long the work took. Hold it from when the work starts until its result
/// is where the next frame will find it; otherwise it costs nothing.
#[must_use = "the work is only waited for while the hold is"]
pub struct Hold(());

impl Hold {
    /// Holds the clock's next frame for work that's starting.
    pub fn new() -> Self {
        HELD.fetch_add(1, Ordering::AcqRel);
        Hold(())
    }
}

impl Default for Hold {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        HELD.fetch_sub(1, Ordering::AcqRel);
    }
}

/// How much work in flight there is ([`Hold`]): none, and the next frame can be drawn.
pub fn held() -> u64 {
    HELD.load(Ordering::Acquire)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn stands_still_where_its_set_and_goes_back_to_the_system() {
        let start = now();
        set(Some(start + Duration::from_millis(500)));
        assert!(is_set());
        assert_eq!(now(), start + Duration::from_millis(500));
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(now(), start + Duration::from_millis(500));
        assert_eq!(since(start), Duration::from_millis(500));
        set(None);
        assert!(!is_set());
        assert!(now() >= start);
    }

    #[test]
    fn stands_exactly_at_a_moment_read_from_it() {
        let start = now();
        for millis in [0, 1, 33, 400, 1_000_000] {
            set(Some(start + Duration::from_millis(millis)));
            assert_eq!(now(), start + Duration::from_millis(millis));
        }
        set(None);
    }
}
