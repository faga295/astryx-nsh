use std::{sync::Arc, time::Duration};

use nsh_core::prelude::*;
use unicode_segmentation::UnicodeSegmentation;

/// The upstream natural reveal advances ten UTF-16 units at a time.
const UNITS_PER_FRAME: usize = 10;
// The natural reveal uses one tenth of Astryx’s 130 ms fast motion token.
const TICK: Duration = Duration::from_millis(13);

pub(super) fn displayed_text(
    source: Memo<SharedString>,
    streaming: Prop<bool>,
) -> Signal<SharedString> {
    let displayed = signal(SharedString::default());
    let animate = computed(move || streaming.get() && !reduce_motion());
    effect(move || {
        let target = source.get();
        if !animate.get() {
            displayed.set(target);
        } else if !displayed.with_untracked(|prefix| target.starts_with(prefix.as_str())) {
            // A replacement or replay must never show the previous message.
            displayed.set(SharedString::default());
        }
    });

    // Depend only on whether work is pending. Incoming chunks can then update
    // the target without restarting the frame clock before it gets to run.
    let pending =
        computed(move || animate.get() && displayed.with(|s| s.len()) < source.with(|s| s.len()));
    effect(move || {
        if pending.get() {
            spawn(async move {
                let mut budget = 0;
                while pending.get_untracked() {
                    let frame = next_frame().await;
                    let target = source.get_untracked();
                    let start = displayed.with_untracked(|s| s.len());
                    budget += UNITS_PER_FRAME;
                    let end = next_boundary(&target, start, &mut budget);
                    if end == target.len() {
                        displayed.set(target);
                        break;
                    }
                    if end > start {
                        displayed.set(SharedString::from(Arc::<str>::from(&target[..end])));
                    }
                    timer_until(frame + TICK).await;
                }
            });
        }
    });
    displayed
}

// Carry unused UTF-16 units across ticks when a grapheme straddles the cutoff.
fn next_boundary(text: &str, start: usize, budget: &mut usize) -> usize {
    let mut end = start;
    for grapheme in text[start..].graphemes(true) {
        let width = grapheme.encode_utf16().count();
        if width > *budget {
            break;
        }
        *budget -= width;
        end += grapheme.len();
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_grapheme_spends_the_next_ticks_budget() {
        let source = "👨‍👩‍👧‍👦abcdefghij";
        let mut budget = UNITS_PER_FRAME;
        assert_eq!(next_boundary(source, 0, &mut budget), 0);
        budget += UNITS_PER_FRAME;
        let end = next_boundary(source, 0, &mut budget);
        assert_eq!(&source[..end], "👨‍👩‍👧‍👦abcdefghi");
        assert_eq!(budget, 0);
    }
}
