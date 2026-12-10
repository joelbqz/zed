//! Offscreen: an app whose windows are drawn on no screen, for when no one's meant to see it
//! (tests, an agent checking its work while someone uses the Mac).
//!
//! Its windows are put far off every screen and kept there, drawn as the window in front is,
//! frame after frame as if they could be seen, and always the key window; the app never
//! activates or shows in the Dock. The window server still composites the windows, so a
//! picture of one (`CGWindowListCreateImage`) has all of it, native views included.

use std::sync::atomic::{AtomicBool, Ordering};

static OFFSCREEN: AtomicBool = AtomicBool::new(false);

/// Make every window offscreen. Call it before the platform is made.
pub fn set_offscreen(on: bool) {
    OFFSCREEN.store(on, Ordering::Relaxed);
}

/// Whether windows are offscreen.
pub fn offscreen() -> bool {
    OFFSCREEN.load(Ordering::Relaxed)
}

/// Where an offscreen window's bottom-left corner goes: far off every screen.
pub(crate) const ORIGIN: (f64, f64) = (-30000.0, -30000.0);
