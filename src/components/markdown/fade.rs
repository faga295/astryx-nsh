//! Track fade boundaries in rendered prose, so Markdown delimiters do not
//! consume visible offsets. The clock updates text colors without reparsing.
use std::{collections::VecDeque, sync::LazyLock};

use nsh_base::text_view::{CustomNode, Inline, MarkdownPlugin, MarkdownPlugins};
use nsh_core::{
    prelude::*,
    time::{self, Instant},
};

use crate::theme;

const FADE_MS: u64 = 410;
const MAX_RUNS: usize = 12;
const NODE: &str = "astryx-stream-text";
static EASE: LazyLock<Vec<f32>> =
    LazyLock::new(|| nsh_core::animation::sample_easing(Easing::Bezier(0.24, 1., 0.4, 1.), 101));

#[derive(Clone, Copy)]
pub(super) struct FadeClock {
    origin: Instant,
    elapsed: Signal<u64>,
    until: Signal<u64>,
}

impl FadeClock {
    pub fn new() -> Self {
        let origin = time::now();
        let elapsed = signal(0);
        let until = signal(0);
        let active = computed(move || elapsed.get() < until.get());
        effect(move || {
            if active.get() {
                spawn(async move {
                    while active.get_untracked() {
                        let frame = next_frame().await;
                        elapsed.set(frame.saturating_duration_since(origin).as_millis() as u64);
                    }
                });
            }
        });
        let clock = Self {
            origin,
            elapsed,
            until,
        };
        provide_context(clock);
        // Return a native text span directly. The generic renderCustom slot
        // is an inline attachment, which would split selection and wrapping.
        provide_context(
            use_context::<MarkdownPlugins>()
                .unwrap_or_default()
                .with(FadingText),
        );
        clock
    }

    fn now(self) -> u64 {
        time::now()
            .saturating_duration_since(self.origin)
            .as_millis() as u64
    }

    pub fn stop(self) {
        self.until.set(0);
    }
}

#[derive(Default)]
pub(super) struct FadeHistory {
    previous: SharedString,
    length: usize,
    runs: VecDeque<(usize, u64)>,
}

impl FadeHistory {
    pub fn prepare(
        &mut self,
        source: SharedString,
        clock: FadeClock,
        animate: bool,
        decorate: impl FnOnce(&mut FadeCursor<'_>),
    ) {
        if !source.starts_with(self.previous.as_str()) {
            *self = Self::default();
        }
        self.previous = source;
        let now = clock.now();
        if animate {
            self.runs
                .retain(|&(_, born)| now.saturating_sub(born) < FADE_MS);
            self.runs.push_back((self.length, now));
            if self.runs.len() > MAX_RUNS {
                self.runs.pop_front();
            }
        } else {
            self.runs.clear();
            clock.stop();
        }
        let mut cursor = FadeCursor {
            runs: self.runs.make_contiguous(),
            offset: 0,
        };
        decorate(&mut cursor);
        let length = cursor.offset;
        if animate && length > self.length {
            clock.until.set(now + FADE_MS);
        } else {
            self.runs.retain(|&(start, _)| start < length);
        }
        self.length = length;
    }
}

#[derive(Default)]
pub(super) struct FadeCursor<'a> {
    runs: &'a [(usize, u64)],
    offset: usize,
}

impl FadeCursor<'_> {
    pub fn animating(&self) -> bool {
        !self.runs.is_empty()
    }

    pub fn advance(&mut self, value: &str) {
        self.offset += value.len();
    }

    pub fn text(&mut self, value: &str, link: bool, out: &mut Vec<Inline>) {
        let start = self.offset;
        self.offset += value.len();
        let mut rest = value;
        let mut birth = None;
        for &(boundary, born) in self.runs {
            if boundary >= self.offset {
                break;
            }
            if boundary > start {
                let pos = value.floor_char_boundary(boundary - start);
                let next = &value[pos..];
                push_text(&rest[..rest.len() - next.len()], birth, link, out);
                rest = next;
            }
            birth = Some(born);
        }
        push_text(rest, birth, link, out);
    }
}

fn push_text(value: &str, birth: Option<u64>, link: bool, out: &mut Vec<Inline>) {
    if value.is_empty() {
        return;
    }
    let inline = match birth {
        None => Inline::text(value),
        Some(born) => {
            let mut node = CustomNode::new(NODE).with_text(value);
            node.data = serde_json::json!([born, link]);
            Inline::Custom(node)
        }
    };
    out.push(inline);
}

pub(super) fn render(node: &CustomNode) -> Option<AnyElement> {
    if node.name != NODE {
        return None;
    }
    let clock = use_context::<FadeClock>()?;
    let born = node.data[0].as_u64()?;
    let link = node.data[1].as_bool()?;
    Some(
        text(node.text.clone())
            .text_color(move || {
                let age = clock.elapsed.get().saturating_sub(born).min(FADE_MS);
                let color = if link {
                    theme::accent()
                } else {
                    theme::foreground()
                };
                if reduce_motion() {
                    color
                } else {
                    color.opacity(EASE[(age * 100 / FADE_MS) as usize])
                }
            })
            .into_element(),
    )
}

struct FadingText;
impl MarkdownPlugin for FadingText {
    fn name(&self) -> &str {
        NODE
    }
    fn render(&self, node: &CustomNode) -> Option<AnyElement> {
        render(node)
    }
}
