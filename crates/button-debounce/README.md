# button-debounce

A Rust `no_std` state machine for mechanical buttons. Feed it a GPIO level and
a millisecond timestamp. It emits one `Pressed` or `Released` event when a
new level has persisted for the configured interval. Each sample takes
constant time and the state fits in fixed-size fields. The crate has zero
dependencies.

## Run the trace

```sh
cargo run --quiet --example trace
```

The trace models an active-low button with a 20 ms interval. It contains a
short pulse, bounce on both edges, and samples during a steady hold. The
example asserts the event sequence and prints both the raw and accepted levels.

```text
 34 ms  raw=Low  stable=Low  event=Some(Pressed)
135 ms  raw=High  stable=High  event=Some(Released)
```

## Integrate with a GPIO poll loop

```rust
use button_debounce::{Debouncer, Event, Level};

let mut button = Debouncer::new(Level::High, Level::Low, 20);

assert_eq!(button.sample(14, Level::Low), None);
assert_eq!(button.sample(33, Level::Low), None);
assert_eq!(button.sample(34, Level::Low), Some(Event::Pressed));
```

Pass the initial GPIO reading as the first argument and the electrical level
that means pressed as the second. A pull-up circuit with a button that connects
the pin to ground uses `Level::Low` as its active level. The initial sample
sets the state at boot without emitting an event. Use `is_pressed()` to read
that state, including a button already held at boot.

| Incoming sample | State machine action |
| --- | --- |
| Matches the accepted level | Clear any pending change |
| First observation of the opposite level | Store the sample timestamp |
| Opposite level observed before the interval expires | Keep waiting |
| Opposite level observed at or after the interval | Accept the level and emit one event |

A zero interval accepts changes as soon as they are observed. The
application owns the GPIO reads and the clock. Schedule samples according
to the input latency your application needs. The filter only sees sampled
levels, so transitions between samples can go unobserved.

## Counter rollover

Feed samples in chronological order from the same wrapping `u32` millisecond
clock. Elapsed time is calculated with `now_ms.wrapping_sub(candidate_since)`.
This covers windows that cross zero, provided less than one full counter cycle
has elapsed since the candidate began. For example, from `u32::MAX - 4` to
`2` the elapsed time is 7 ms. Reinitialize from the current GPIO level if
the clock resets or the interval since the last sample is unknown.

## Verify

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
rustup target add thumbv6m-none-eabi
cargo build --locked --lib --target thumbv6m-none-eabi
```

The tests run on the host using supplied timestamps. The cross-build checks the
library for a bare-metal Cortex-M0/M0+ target. The example simulates GPIO levels.
