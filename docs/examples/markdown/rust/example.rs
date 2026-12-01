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
    let streaming = signal(false);
    view()
        .min_w_0()
        .gap(px(12.))
        .child(
            markdown(move || {
                if streaming.get() {
                    format!("{SOURCE}\n\nReceiving **results")
                } else {
                    SOURCE.to_owned()
                }
            })
            .density(MarkdownDensity::Compact)
            .is_streaming(streaming)
            .on_link_click(SyncCallbackProp::sync(
                move |destination: SharedString| {
                    href.set(destination);
                    MarkdownLinkDecision::Prevent
                },
            )),
        )
        .child(text(move || {
            let href = href.get();
            if href.is_empty() {
                "Select a link to inspect its destination.".to_owned()
            } else {
                format!("Selected link: {href}")
            }
        }))
        .child(
            button(move || {
                if streaming.get() {
                    "Reset notes"
                } else {
                    "Preview streaming"
                }
            })
            .on_click(move || streaming.update(|current| *current = !*current)),
        )
}
