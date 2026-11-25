#![no_std]
#![forbid(unsafe_code)]
//! Debounce GPIO input by feeding raw levels and monotonic millisecond ticks.
//!
//! ```
//! use button_debounce::{Debouncer, Event, Level};
//!
//! let mut button = Debouncer::new(Level::High, Level::Low, 20);
//! assert_eq!(button.sample(100, Level::Low), None);
//! assert_eq!(button.sample(119, Level::Low), None);
//! assert_eq!(button.sample(120, Level::Low), Some(Event::Pressed));
//! assert!(button.is_pressed());
//! ```

/// A raw GPIO level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Low,
    High,
}

/// A change in the debounced button state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Pressed,
    Released,
}

/// A polling state machine for one button.
pub struct Debouncer {
    stable_level: Level,
    active_level: Level,
    debounce_ms: u32,
    candidate_since: Option<u32>,
}

impl Debouncer {
    /// Trust `initial_level` as the stable state at startup.
    ///
    /// Use `Level::Low` as `active_level` for an active-low button.
    /// With `debounce_ms == 0`, each observed change is accepted immediately.
    pub const fn new(initial_level: Level, active_level: Level, debounce_ms: u32) -> Self {
        Self {
            stable_level: initial_level,
            active_level,
            debounce_ms,
            candidate_since: None,
        }
    }

    /// Return the last accepted GPIO level.
    pub const fn stable_level(&self) -> Level {
        self.stable_level
    }

    /// Return whether the last accepted level corresponds to a press.
    pub fn is_pressed(&self) -> bool {
        self.stable_level == self.active_level
    }

    /// Process one raw sample and emit an event when the level becomes stable.
    ///
    /// Supply samples in chronological order from the same wrapping `u32`
    /// millisecond clock. The elapsed time since a pending change began must
    /// be shorter than a full counter cycle. A return to the accepted level
    /// cancels the pending change. The event is emitted at the first sample
    /// of the new level at or beyond the debounce interval.
    pub fn sample(&mut self, now_ms: u32, level: Level) -> Option<Event> {
        if level == self.stable_level {
            self.candidate_since = None;
            return None;
        }

        // A binary input has exactly one level opposite the stable level.
        let since = *self.candidate_since.get_or_insert(now_ms);
        if now_ms.wrapping_sub(since) < self.debounce_ms {
            return None;
        }

        self.stable_level = level;
        self.candidate_since = None;
        Some(if self.is_pressed() {
            Event::Pressed
        } else {
            Event::Released
        })
    }
}
