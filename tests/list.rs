#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    CallbackProp, ListEdge, ListEdgeCompensation, ListItemAlign, NodeContent, list, list_item,
};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

#[component]
fn ListScene() -> impl IntoElement {
    let activations = signal(0_u32);
    view()
        .w(px(240.))
        .child(
            list()
                .header(NodeContent::new(|| view().child(text("Rich collection"))))
                .child(
                    list_item("")
                        .label(NodeContent::new(|| view().child(text("Primary action"))))
                        .description(NodeContent::new(|| {
                            view().child(text("Rich supporting content"))
                        }))
                        .align(ListItemAlign::FirstLine)
                        .is_disabled(false)
                        .disabled(true)
                        .is_selected(false)
                        .selected(true)
                        .on_click(CallbackProp::sync(move |()| {
                            activations.update(|n| *n += 1)
                        })),
                )
                .child(
                    list_item("Unavailable")
                        .is_disabled(true)
                        .on_click(CallbackProp::sync(move |()| {
                            activations.update(|n| *n += 100)
                        })),
                )
                .child(list_item("Static row")),
        )
        .child(text(move || format!("Activations: {}", activations.get())))
}

#[test]
fn callback_enables_rows_and_canonical_state_overrides_legacy_aliases() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ListScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("role:list[Rich collection]")?;
    app.wait_for("role:button[Primary action]")?;
    let action = app
        .screen()
        .accessibility(Some("role:button[Primary action]"))?
        .unwrap();
    assert!(!action.disabled);
    assert!(!action.selected);
    assert_eq!(
        action.description.as_deref(),
        Some("Rich supporting content")
    );
    assert!(
        app.screen()
            .accessibility(Some("role:button[Unavailable]"))?
            .unwrap()
            .disabled
    );
    assert!(
        app.screen()
            .accessibility(Some("role:button[Static row]"))?
            .is_none()
    );
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Activations: 1")?;
    app.press("role:button[Primary action]")?;
    app.wait_for("Activations: 2")?;
    Ok(())
}

#[component]
fn EdgeScene() -> impl IntoElement {
    view()
        .w(px(200.))
        .child(
            list()
                .edge(ListEdge::Padded)
                .child(list_item("").label(NodeContent::new(|| text("Padded").test_id("padded")))),
        )
        .child(
            list()
                .edge(ListEdge::Outset)
                .child(list_item("").label(NodeContent::new(|| text("Outset").test_id("outset")))),
        )
        .child(
            list()
                .edge(ListEdge::Bleed)
                .child(list_item("").label(NodeContent::new(|| text("Bleed").test_id("bleed")))),
        )
        .child(
            list()
                .edge(ListEdge::Flush)
                .edge_compensation(ListEdgeCompensation::Inline)
                .child(list_item("").label(NodeContent::new(|| text("Flush").test_id("flush")))),
        )
}

#[test]
fn edge_treatments_fall_back_without_a_participating_container() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(windowed_root::<EdgeScene>()))
        .map_err(|error| error.to_string())?;
    app.wait_for("id:flush")?;
    let x = |id| {
        app.screen()
            .layout(id)
            .map(|layout| layout.unwrap().bounds.origin.x.0)
    };
    assert_eq!(x("id:padded")?, x("id:outset")?);
    assert_eq!(x("id:padded")?, x("id:bleed")?);
    assert_eq!(x("id:padded")? - x("id:flush")?, 8.);
    Ok(())
}

#[test]
fn list_click_event_can_cancel_only_the_current_navigation() -> Result<(), String> {
    let source = r#"
import {mount, signal, Text, View} from 'nsh';
import {ListItem} from 'astryx-nsh/native';
mount(() => {
  const calls = signal(0);
  return View({children: [
    ListItem({label: 'Follow link', href: 'https://example.com/list', onClick: event => {
      if (event.defaultPrevented) throw new Error('reused click event');
      if (calls() === 0) {
        event.preventDefault();
        if (!event.defaultPrevented || event.detail === 0) throw new Error('missing pointer event');
      } else {
        if (event.detail !== 0) throw new Error('missing keyboard event');
        Promise.resolve().then(() => event.preventDefault());
      }
      calls.set(calls() + 1);
      return new Promise(() => {});
    }}),
    Text({get children() { return 'Clicks ' + calls(); }})
  ]});
});
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("role:link[Follow link]")?;
    app.press("role:link[Follow link]")?;
    app.wait_for("Clicks 1")?;
    assert!(app.screen().opened_urls().is_empty());
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Clicks 2")?;
    assert_eq!(app.screen().opened_urls(), ["https://example.com/list"]);
    Ok(())
}
