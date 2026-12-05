#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{StackDirection, button, stack, stack_item};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

#[component]
fn StatefulChild() -> impl IntoElement {
    let count = signal(0_u32);
    button("Count child")
        .on_click(move || count.update(|n| *n += 1))
        .child(text(move || format!("Child count: {}", count.get())))
}

#[component]
fn ScrollScene() -> impl IntoElement {
    let enabled = signal(false);
    let horizontal = signal(false);
    view()
        .child(button("Toggle scrolling").on_click(move || enabled.update(|v| *v = !*v)))
        .child(button("Change axis").on_click(move || horizontal.update(|v| *v = !*v)))
        .child(
            stack()
                .width(DefiniteLength::from(px(140.)))
                .height(DefiniteLength::from(px(90.)))
                .is_scrollable(enabled)
                .direction(move || {
                    if horizontal.get() {
                        StackDirection::Horizontal
                    } else {
                        StackDirection::Vertical
                    }
                })
                .child(
                    view()
                        .w(px(200.))
                        .h(px(150.))
                        .flex_shrink_0()
                        .child(stateful_child()),
                ),
        )
        .child(
            stack_item()
                .w(px(140.))
                .h(px(90.))
                .is_scrollable(enabled)
                .child(text("Item content")),
        )
}

#[test]
fn scroll_mode_and_axis_update_without_remounting_children() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<ScrollScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Child count: 0")?;
    app.press("Count child")?;
    app.wait_for("Child count: 1")?;
    let axes = |app: &Headless| {
        app.screen()
            .layout_nodes()
            .into_iter()
            .filter_map(|node| node.scroll.map(|scroll| scroll.horizontal))
            .collect::<Vec<_>>()
    };
    assert!(axes(&app).is_empty());
    app.press("Toggle scrolling")?;
    assert_eq!(axes(&app), vec![false, false]);
    assert!(
        app.screen().shows("Child count: 1"),
        "visible text: {:?}",
        app.screen().texts()
    );
    app.press("Change axis")?;
    assert_eq!(axes(&app), vec![true, false]);
    assert!(
        app.screen().shows("Child count: 1"),
        "visible text: {:?}",
        app.screen().texts()
    );
    app.press("Toggle scrolling")?;
    assert!(axes(&app).is_empty());
    assert!(
        app.screen().shows("Child count: 1"),
        "visible text: {:?}",
        app.screen().texts()
    );
    Ok(())
}

#[test]
fn directed_stacks_apply_axis_overrides_and_react_to_alignment_changes() -> Result<(), String> {
    use nsh_engine::Bundle;

    let source = r#"
import {mount, signal, View} from 'nsh';
import {Button, HStack, VStack} from 'astryx-nsh/native';
mount(() => {
  const end = signal(false);
  const cell = id => View({testID:id, style:{width:10, height:10}});
  return View({children:[
    HStack({width:100, height:80, justify:'center', align:'center', gap:1,
      get hAlign(){return end() ? 'end' : 'start'},
      get vAlign(){return end() ? 'end' : 'start'}, children:[cell('h1'),cell('h2')]}),
    VStack({width:100, height:80, justify:'center', align:'center', gap:1,
      get hAlign(){return end() ? 'end' : 'start'},
      get vAlign(){return end() ? 'end' : 'start'}, children:[cell('v1'),cell('v2')]}),
    Button({label:'Move', onClick:()=>end.set(true)})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("Move")?;
    let position = |app: &Headless, id: &str| {
        let bounds = app.screen().layout(id).unwrap().unwrap().bounds;
        (bounds.origin.x.0, bounds.origin.y.0)
    };
    let h = position(&app, "id:h1");
    let v = position(&app, "id:v1");
    assert_eq!(position(&app, "id:h2"), (h.0 + 14., h.1));
    assert_eq!(position(&app, "id:v2"), (v.0, v.1 + 14.));
    app.press("Move")?;
    assert_eq!(position(&app, "id:h1"), (h.0 + 76., h.1 + 70.));
    assert_eq!(position(&app, "id:v1"), (v.0 + 90., v.1 + 56.));
    Ok(())
}
