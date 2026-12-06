use button_debounce::Event::{Pressed, Released};
use button_debounce::Level::{High, Low};
use button_debounce::{Debouncer, Event, Level};

fn check(button: &mut Debouncer, samples: &[(u32, Level, Option<Event>)]) {
    for &(time_ms, level, expected) in samples {
        assert_eq!(button.sample(time_ms, level), expected, "at {time_ms} ms");
    }
}

#[test]
fn bouncing_press_and_release_emit_one_event_each() {
    let mut button = Debouncer::new(High, Low, 20);
    check(
        &mut button,
        &[
            (10, Low, None),
            (12, High, None),
            (14, Low, None),
            (33, Low, None),
            (34, Low, Some(Pressed)),
            (50, Low, None),
        ],
    );
    assert!(button.is_pressed());
    assert_eq!(button.stable_level(), Low);
    check(
        &mut button,
        &[
            (110, High, None),
            (112, Low, None),
            (115, High, None),
            (134, High, None),
            (135, High, Some(Released)),
            (150, High, None),
        ],
    );
    assert!(!button.is_pressed());
    assert_eq!(button.stable_level(), High);
}

#[test]
fn short_pulse_cancels_pending_change() {
    let mut button = Debouncer::new(High, Low, 10);
    check(
        &mut button,
        &[
            (5, Low, None),
            (14, High, None),
            (100, Low, None),
            (109, Low, None),
            (110, Low, Some(Pressed)),
        ],
    );
}

#[test]
fn sparse_samples_commit_on_the_first_sample_past_threshold() {
    let mut button = Debouncer::new(High, Low, 20);
    check(
        &mut button,
        &[
            (10, Low, None),
            (35, Low, Some(Pressed)),
            (10_000, Low, None),
        ],
    );
}

#[test]
fn active_high_button_can_start_pressed() {
    let mut button = Debouncer::new(High, High, 5);
    assert!(button.is_pressed());
    check(
        &mut button,
        &[
            (0, High, None),
            (1, Low, None),
            (6, Low, Some(Released)),
            (7, High, None),
            (12, High, Some(Pressed)),
        ],
    );
}

#[test]
fn rollover_preserves_the_pending_window() {
    let mut button = Debouncer::new(High, Low, 7);
    check(
        &mut button,
        &[
            (u32::MAX - 4, Low, None),
            (u32::MAX, Low, None),
            (0, Low, None),
            (1, Low, None),
            (2, Low, Some(Pressed)),
            (3, Low, None),
        ],
    );
}

#[test]
fn repeated_samples_at_the_same_tick_do_not_advance_time() {
    let mut button = Debouncer::new(High, Low, 1);
    check(
        &mut button,
        &[
            (15, Low, None),
            (15, Low, None),
            (15, High, None),
            (15, Low, None),
            (16, Low, Some(Pressed)),
        ],
    );
}

#[test]
fn zero_interval_accepts_each_observed_change_immediately() {
    let mut button = Debouncer::new(Low, High, 0);
    check(
        &mut button,
        &[
            (0, Low, None),
            (0, High, Some(Pressed)),
            (0, High, None),
            (0, Low, Some(Released)),
        ],
    );
}
