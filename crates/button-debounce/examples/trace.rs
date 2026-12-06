use button_debounce::{Debouncer, Event, Level};

fn main() {
    use Level::{High, Low};

    let mut button = Debouncer::new(High, Low, 20);
    let samples = [
        (0, High),
        (4, Low),
        (7, High),
        (10, Low),
        (12, High),
        (14, Low),
        (33, Low),
        (34, Low),
        (100, Low),
        (110, High),
        (112, Low),
        (115, High),
        (134, High),
        (135, High),
        (150, High),
    ];

    let mut pressed_at = None;
    let mut released_at = None;
    for (time_ms, raw) in samples {
        let event = button.sample(time_ms, raw);
        match event {
            Some(Event::Pressed) => assert!(pressed_at.replace(time_ms).is_none()),
            Some(Event::Released) => assert!(released_at.replace(time_ms).is_none()),
            None => {}
        }
        println!(
            "{time_ms:>3} ms  raw={raw:?}  stable={:?}  event={event:?}",
            button.stable_level(),
        );
    }
    assert_eq!((pressed_at, released_at), (Some(34), Some(135)));
}
