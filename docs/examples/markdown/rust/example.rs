use std::time::Duration;

use astryx_nsh::{MarkdownDensity, MarkdownLinkDecision, SyncCallbackProp, button, markdown};
use nsh_core::prelude::*;

const SOURCE: &str = r#"# Workspace notes

Read the [setup guide](https://example.com/setup) before running `nsh check`.

- Check the **working tree**.
- Review the *test results*.

```sh
nsh check docs/examples
```"#;

pub fn scene() -> impl IntoElement {
    let href = signal(SharedString::default());
    let received = signal(0);
    let streaming = computed(move || received.get() < SOURCE.len());
    let play = move || {
        received.set(0);
        spawn(async move {
            let mut end = 0;
            while end < SOURCE.len() {
                timer(Duration::from_millis(fastrand::u64(30..90))).await;
                let count = fastrand::usize(2..=9);
                end += SOURCE[end..]
                    .chars()
                    .take(count)
                    .map(char::len_utf8)
                    .sum::<usize>();
                received.set(end);
            }
        });
    };
    play();

    view()
        .min_w_0()
        .gap(px(12.))
        .child(
            markdown(move || SOURCE[..received.get()].to_owned())
                .density(MarkdownDensity::Compact)
                .is_streaming(streaming)
                .on_link_click(SyncCallbackProp::sync(move |destination: SharedString| {
                    href.set(destination);
                    MarkdownLinkDecision::Prevent
                })),
        )
        .child(text(move || {
            if streaming.get() {
                return format!("Received {} of {} characters", received.get(), SOURCE.len());
            }
            let href = href.get();
            if href.is_empty() {
                "Select a link to inspect its destination.".to_owned()
            } else {
                format!("Selected link: {href}")
            }
        }))
        .child(
            button("Replay stream")
                .is_disabled(streaming)
                .on_click(play),
        )
}
