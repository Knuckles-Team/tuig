//! TUIG-RUNTIME-R041: the window stays quick with a long conversation.
#![cfg(unix)]
#[path = "support/screen.rs"]
mod support;
use std::time::{Duration, Instant};
use support::{painted, text_of, window};
use tuig_native::door::client::News;
use tuig_native::door::updates::Update;
use tuig_native::work::look::{Colours, Look};
use tuig_native::work::talk::Phase;

const LINES: usize = 10_000;
/// A test build without optimization is about this many times slower than a release.
const SLOWER: u32 = if cfg!(debug_assertions) { 10 } else { 1 };

// spec: TUIG-RUNTIME-R041.1
#[test]
fn a_key_shows_in_time_with_a_long_conversation() {
    let mut window = window();
    let look = Look::new("canopy", Colours::All);
    window.talk().phase = Phase::Running;
    for part in 0..100 {
        let text = (0..LINES / 100).map(|at| format!("- **{part}** line {at} with `code`\n"));
        let update = Update::Text(text.collect());
        window.receive(News::Update { tab: 1, update });
        let update = Update::Person(format!("message {part}"));
        window.receive(News::Update { tab: 1, update });
    }
    let started = Instant::now();
    painted(&mut window, (120, 40), &look);
    let first = started.elapsed();
    assert!(
        first < Duration::from_millis(100) * SLOWER,
        "the first frame took {first:?}"
    );
    let mut times = Vec::new();
    for at in 0..100 {
        window.talk().draft.insert("x");
        window.talk().above_end = at * 40;
        let started = Instant::now();
        painted(&mut window, (120, 40), &look);
        times.push(started.elapsed());
    }
    times.sort_unstable();
    let slow = times[94];
    assert!(
        slow < Duration::from_millis(16) * SLOWER,
        "a key took {slow:?}"
    );
    let (buffer, _) = painted(&mut window, (120, 40), &look);
    assert!(
        !text_of(&buffer).contains("message 0 "),
        "only what is seen is drawn"
    );
    println!("first frame {first:?}, a key {slow:?}");
}
