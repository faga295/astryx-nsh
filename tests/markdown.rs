#![cfg(not(target_arch = "wasm32"))]
use astryx_nsh::{
    MarkdownCodeProps, MarkdownComponents, MarkdownDisplay, MarkdownLinkDecision, MarkdownRenderer,
    SyncCallbackProp, markdown,
};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
#[component]
fn MarkdownScene() -> impl IntoElement {
    let selected = signal(SharedString::default());
    view()
        .w(px(900.))
        .child(
            markdown("[Reference](https://example.com)\n\n```rust\nlet x = 1;\n```")
                .components(MarkdownComponents {
                    code: Some(MarkdownRenderer::new(|props: &MarkdownCodeProps| {
                        text(format!("Custom code: {}", props.code))
                    })),
                    ..Default::default()
                })
                .content_width(Some(DefiniteLength::from(px(0.))))
                .on_link_click(SyncCallbackProp::sync(move |href: SharedString| {
                    selected.set(href);
                    MarkdownLinkDecision::Prevent
                })),
        )
        .child(markdown("# inline **content**").display(MarkdownDisplay::Inline))
        .child(text(move || format!("Selected: {}", selected.get())))
}
#[test]
fn custom_renderers_and_cancelable_links_work_in_a_native_scene() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<MarkdownScene>()))
        .map_err(|e| e.to_string())?;
    app.wait_for("Custom code: let x = 1;")?;
    app.wait_for("# inline content")?;
    app.press("role:link[Reference]")?;
    app.wait_for("Selected: https://example.com")?;
    Ok(())
}

#[test]
fn link_callbacks_only_cancel_on_synchronous_false_and_ignore_promises() -> Result<(), String> {
    use nsh_core::platform::{Idiom, Os};
    use nsh_engine::Bundle;
    let source = r#"
import {mount, signal, View, Text} from 'nsh';
import {Markdown} from 'astryx-nsh';
mount(() => {
  const errors = signal(0), cancelled = signal(false);
  const onLinkError = () => errors.update(n => n + 1);
  return View({children: [
    Markdown({children: '[Cancel](https://example.com/cancel)', onLinkClick: () => {cancelled.set(true); return false;}, onLinkError}),
    Markdown({children: '[Pending](https://example.com/pending)', onLinkClick: () => new Promise(() => {}), onLinkError}),
    Markdown({children: '[Resolved](https://example.com/resolved)', onLinkClick: () => Promise.resolve(false), onLinkError}),
    Text({get children() { return `Navigation errors:${errors()} cancelled:${cancelled()}`; }})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.fail_open_urls("https://example.com/*")?;
    app.wait_for("role:link[Cancel]")?;
    app.press("role:link[Cancel]")?;
    app.wait_for("text:Navigation errors:0 cancelled:true")?;
    app.press("role:link[Pending]")?;
    app.wait_for("text:Navigation errors:1 cancelled:true")?;
    app.press("role:link[Resolved]")?;
    app.wait_for("text:Navigation errors:2 cancelled:true")
}
