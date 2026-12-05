#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{ChatToolCallData, NodeContent};
use nsh_core::{
    element::Renderer,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};

#[component]
fn ArrayContentScene() -> impl IntoElement {
    view().flex_row().gap(px(8.)).child(
        NodeContent::List(vec![
            "First array item".into(),
            NodeContent::Empty,
            false.into(),
            "Second array item".into(),
        ])
        .render(0, "array"),
    )
}

#[test]
fn content_arrays_are_transparent_and_empty_values_do_not_take_layout_space() -> Result<(), String>
{
    let mut app = Headless::start(EngineConfig::new(windowed_root::<ArrayContentScene>()))
        .map_err(|error| format!("start array content: {error}"))?;
    app.wait_for("Second array item")?;
    let first = app
        .screen()
        .layout("text:First array item")?
        .unwrap()
        .bounds;
    let second = app
        .screen()
        .layout("text:Second array item")?
        .unwrap()
        .bounds;
    assert_eq!(second.origin.y, first.origin.y);
    assert_eq!(second.origin.x, first.origin.x + first.size.width + px(8.));
    Ok(())
}
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Props)]
struct ContentProbeProps {
    content: Prop<NodeContent>,
    data: Prop<ChatToolCallData>,
    render_data: Prop<Option<Renderer<ChatToolCallData>>>,
    #[prop(default)]
    version: Prop<f64>,
}

#[component]
fn ContentProbe(props: ContentProbeProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .child(dynamic(move || {
            props.version.get();
            props.content.get().render(cx.__host(), "payload")
        }))
        .child(dynamic(move || {
            props
                .render_data
                .get()
                .map(|render| render.render("data", props.data.get()))
        }))
}

#[native_module("node-content-test")]
fn native(registry: &mut Registry) {
    registry.register::<ContentProbe>();
}

#[test]
fn nested_jsx_retains_state_events_and_data_identity_and_disposes_replacements()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Button} from 'astryx-nsh/native';
import {ContentProbe} from 'node-content-test';
mount(() => {
  const version = signal(0), second = signal(false), visible = signal(true);
  const made = signal(0), disposed = signal(0);
  const data = {fn: () => 42}; data.self = data;
  function content(name) {
    return () => {
      made.update(n => n + 1);
      const count = signal(0);
      cleanup(() => disposed.update(n => n + 1));
      return View({children: [
        Button({label: `Increment ${name}`, onClick: () => count.update(n => n + 1)}),
        Text({get children() { return `${name}:${count()}`; }})
      ]});
    };
  }
  const first = content('A'), replacement = content('B');
  return View({children: [
    Button({label: 'Refresh host', onClick: () => version.update(n => n + 1)}),
    Button({label: 'Replace content', onClick: () => second.set(true)}),
    Button({label: 'Remove content', onClick: () => visible.set(false)}),
    ContentProbe({
      get version() { return version(); },
      get content() { version(); return visible() ? (second() ? replacement : first) : null; },
      data,
      renderData: value => Text({children: value === data && value.self === data && value.fn === data.fn && value.fn() === 42 ? 'Data identity preserved' : 'Data identity broken'})
    }),
    ContentProbe({content: Text({children: 'Direct JSX node'}), data}),
    Text({get children() { return `Made:${made()} Disposed:${disposed()}`; }})
  ]});
});
"#,
    )?;
    app.wait_for("Data identity preserved")?;
    app.wait_for("Direct JSX node")?;
    app.wait_for("Made:1 Disposed:0")?;
    app.press("Increment A")?;
    app.wait_for("A:1")?;
    app.press("Refresh host")?;
    app.wait_for("A:1")?;
    assert!(
        app.screen().shows("Made:1 Disposed:0"),
        "same JavaScript content identity must not remount"
    );
    app.press("Replace content")?;
    app.wait_for("B:0")?;
    app.wait_for("Made:2 Disposed:1")?;
    app.press("Increment B")?;
    app.wait_for("B:1")?;
    app.press("Remove content")?;
    app.wait_for("Made:2 Disposed:2")?;
    app.wait_for_gone("Increment B", Duration::from_secs(2))
}

#[test]
fn markdown_changes_render_functions_with_the_same_payload_without_remounting_stable_functions()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, cleanup, View, Text} from 'nsh';
import {Button, Markdown} from 'astryx-nsh/native';
mount(() => {
  const second = signal(false), refresh = signal(0);
  const a = signal(0), b = signal(0), disposed = signal(0);
  function A(props) {
    a.update(n => n + 1); cleanup(() => disposed.update(n => n + 1));
    return Text({get children() { return `Renderer A:${props.code.trim()}`; }});
  }
  function B(props) {
    b.update(n => n + 1); cleanup(() => disposed.update(n => n + 1));
    return Text({get children() { return `Renderer B:${props.code.trim()}`; }});
  }
  return View({children: [
    Button({label: 'Refresh renderer', onClick: () => refresh.update(n => n + 1)}),
    Button({label: 'Replace renderer', onClick: () => second.set(true)}),
    Markdown({children: '```\nsame payload\n```', get components() { refresh(); return {code: second() ? B : A}; }}),
    Text({get children() { return `A=${a()} B=${b()} Disposed=${disposed()}`; }})
  ]});
});
"#,
    )?;
    app.wait_for("Renderer A:same payload")?;
    app.wait_for("A=1 B=0 Disposed=0")?;
    app.press("Refresh renderer")?;
    assert!(app.screen().shows("A=1 B=0 Disposed=0"));
    app.press("Replace renderer")?;
    app.wait_for("Renderer B:same payload")?;
    app.wait_for("A=1 B=1 Disposed=1")?;
    app.wait_for_gone("Renderer A:same payload", Duration::from_secs(2))
}

#[test]
fn chat_calls_keep_nested_content_and_distinguish_null_missing_and_cyclic_data()
-> Result<(), String> {
    let mut app = start(
        r#"
import {mount, signal, View, Text} from 'nsh';
import {Button, ChatToolCalls} from 'astryx-nsh/native';
mount(() => {
  const clicked = signal(0);
  const data = {fn: () => 42}; data.self = data;
  return View({children: [
    ChatToolCalls({calls: [{name: 'Rich call', stats: Text({children: 'Rich stats'}), resultDetail: () => Button({label: 'Detail action', onClick: () => clicked.update(n => n + 1)})}]}),
    ChatToolCalls({defaultIsExpanded: true, calls: [
      {name: 'Missing', key: 'missing'},
      {name: 'Null', key: 'null', data: null},
      {name: 'Cyclic', key: 'cyclic', data}
    ], renderStats: item => Text({children:
      item.key === 'missing' && item.data === undefined ? 'Missing preserved' :
      item.key === 'null' && item.data === null ? 'Null preserved' :
      item.key === 'cyclic' && item.data === data && item.data.self === data && item.data.fn() === 42 ? 'Cyclic preserved' : 'Data mismatch'
    })}),
    Text({get children() { return `Detail clicks:${clicked()}`; }})
  ]});
});
"#,
    )?;
    app.wait_for("Rich stats")?;
    app.wait_for("Missing preserved")?;
    app.wait_for("Null preserved")?;
    app.wait_for("Cyclic preserved")?;
    app.press("Rich call · Complete")?;
    app.wait_for("Detail action")?;
    app.press("Detail action")?;
    app.wait_for("Detail clicks:1")?;
    assert!(!app.screen().shows("Data mismatch"));
    Ok(())
}

fn start(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    config.ui_sets = vec![astryx_nsh::registry(), registry()];
    Headless::start(config).map_err(|error| format!("start JavaScript content: {error}"))
}
