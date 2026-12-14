#![cfg(not(target_arch = "wasm32"))]
use astryx_nsh::{
    CheckboxChangeAction, CheckboxChangeHandler, CheckboxFocusHandler, CheckboxInputSize,
    CheckboxValue, InputStatus, InputStatusType, checkbox_input,
};
use nsh_core::{
    Checked,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::task::{Poll, Waker};

#[component]
fn CheckboxScene() -> impl IntoElement {
    let value = signal(CheckboxValue::Indeterminate);
    let changes = signal(0);
    let actions = signal(0);
    let disabled_ref = component_ref::<astryx_nsh::CheckboxInput>();
    let focus_state = signal("Not focused");
    let completion = stored((false, None::<Waker>));
    view()
        .w(px(400.))
        .gap(px(12.))
        .child(
            checkbox_input("Mixed")
                .value(value)
                .size(CheckboxInputSize::Sm)
                .on_change(Some(CheckboxChangeHandler::new(move |checked, event| {
                    assert!(checked == event.target().checked);
                    changes.update(|n| *n += 1);
                    value.set(checked.into());
                }))),
        )
        .child(
            checkbox_input("Disabled")
                .component_ref(&disabled_ref)
                .value(CheckboxValue::Indeterminate)
                .is_disabled(true)
                .disabled_message(Some("Managed by administrator".into()))
                .on_focus(Some(CheckboxFocusHandler::new(move |_| {
                    focus_state.set("Disabled focused");
                })))
                .on_change(Some(CheckboxChangeHandler::new(move |_, _| {
                    changes.update(|n| *n += 1);
                }))),
        )
        .child(
            checkbox_input("Readonly")
                .value(CheckboxValue::Checked)
                .is_read_only(true)
                .on_focus(Some(CheckboxFocusHandler::new(move |_| {
                    focus_state.set("Readonly focused");
                })))
                .on_change(Some(CheckboxChangeHandler::new(move |_, _| {
                    changes.update(|n| *n += 1);
                }))),
        )
        .child(
            checkbox_input("Loading")
                .value(CheckboxValue::Indeterminate)
                .is_loading(true)
                .on_change(Some(CheckboxChangeHandler::new(move |_, _| {
                    changes.update(|n| *n += 1);
                }))),
        )
        .child(
            checkbox_input("Cancelled")
                .value(CheckboxValue::Unchecked)
                .on_change(Some(CheckboxChangeHandler::new(move |_, event| {
                    changes.update(|n| *n += 1);
                    event.prevent_default();
                })))
                .change_action(Some(CheckboxChangeAction::new(move |_, _| async move {
                    actions.update(|n| *n += 1);
                    Ok(())
                }))),
        )
        .child(
            checkbox_input("Async")
                .value(CheckboxValue::Unchecked)
                .change_action(Some(CheckboxChangeAction::new(move |_, _| async move {
                    actions.update(|n| *n += 1);
                    completion.replace((false, None));
                    std::future::poll_fn(move |cx| {
                        completion.with(|(ready, waker)| {
                            if *ready {
                                Poll::Ready(())
                            } else {
                                *waker = Some(cx.waker().clone());
                                Poll::Pending
                            }
                        })
                    })
                    .await;
                    Err("Expected test rejection".into())
                }))),
        )
        .child(astryx_nsh::button("Finish action").on_click(move || {
            let waker = completion.with(|(ready, waker)| {
                *ready = true;
                waker.take()
            });
            if let Some(waker) = waker {
                waker.wake();
            }
        }))
        .child(
            checkbox_input("Hidden")
                .value(CheckboxValue::Unchecked)
                .is_label_hidden(true)
                .description(Some("Still described".into()))
                .status(Some(InputStatus {
                    r#type: InputStatusType::Error,
                    message: Some("Needs attention".into()),
                })),
        )
        .child(text(move || {
            format!("Changes: {} Actions: {}", changes.get(), actions.get())
        }))
        .child(text(move || focus_state.get()))
        .child(astryx_nsh::button("Focus disabled").on_click(move || {
            disabled_ref
                .api::<astryx_nsh::CheckboxInputApi>()
                .expect("mounted input")
                .focus();
        }))
}
fn app() -> Result<Headless, String> {
    let mut config = EngineConfig::new(windowed_root::<CheckboxScene>());
    config.environment.os = Os::Linux;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|e| e.to_string())
}
#[test]
fn tristate_keyboard_preserves_disabled_semantics_and_nsh_focus_limit() -> Result<(), String> {
    let mut app = app()?;
    app.wait_for("role:checkbox[Mixed]")?;
    app.hover("role:checkbox[Disabled]")?;
    app.wait_for("Managed by administrator")?;
    app.hover("role:checkbox[Mixed]")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Mixed]"))?
            .unwrap()
            .checked,
        Some(Checked::Mixed)
    );
    app.press_key("tab")?;
    app.press_key("enter")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Mixed]"))?
            .unwrap()
            .checked,
        Some(Checked::Mixed)
    );
    app.press_key("space")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Mixed]"))?
            .unwrap()
            .checked,
        Some(Checked::True)
    );
    app.press("role:checkbox[Mixed]")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Mixed]"))?
            .unwrap()
            .checked,
        Some(Checked::False)
    );
    app.press_key("tab")?;
    // Disabled CheckboxInput stays focusable in Tab order so disabledMessage is keyboard-discoverable (#158).
    app.wait_for("Disabled focused")?;
    app.press_key("space")?;
    app.press_key("enter")?;
    app.press("role:checkbox[Disabled]")?;
    let disabled = app
        .screen()
        .accessibility(Some("role:checkbox[Disabled]"))?
        .unwrap();
    assert_eq!(disabled.checked, Some(Checked::Mixed));
    let disabled_desc = disabled.description.as_deref().unwrap_or_default();
    assert!(
        disabled_desc.contains("Disabled"),
        "expected standalone Disabled state in description, got: {disabled_desc}"
    );
    assert!(
        disabled_desc.contains("Managed by administrator"),
        "expected disabledMessage in description, got: {disabled_desc}"
    );
    app.press_key("tab")?;
    app.wait_for("Readonly focused")?;
    app.press_key("space")?;
    app.press("role:checkbox[Readonly]")?;
    app.press("role:checkbox[Loading]")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Readonly]"))?
            .unwrap()
            .checked,
        Some(Checked::True)
    );
    assert_eq!(
        app.screen()
            .accessibility(Some("role:checkbox[Loading]"))?
            .unwrap()
            .checked,
        Some(Checked::Mixed)
    );
    assert!(app.screen().shows("Changes: 2 Actions: 0"));
    app.press("Focus disabled")?;
    app.wait_for("Disabled focused")?;
    app.hover("role:checkbox[Mixed]")?;
    app.wait_for_gone(
        "Managed by administrator",
        std::time::Duration::from_secs(1),
    )?;
    app.hover("role:checkbox[Disabled]")?;
    app.wait_for("Managed by administrator")?;
    app.press("role:checkbox[Mixed]")?;
    app.wait_for_gone(
        "Managed by administrator",
        std::time::Duration::from_secs(1),
    )?;
    Ok(())
}
#[test]
fn cancel_order_async_recovery_hidden_description_and_geometry() -> Result<(), String> {
    let mut app = app()?;
    app.wait_for("role:checkbox[Cancelled]")?;
    app.press("role:checkbox[Cancelled]")?;
    assert!(app.screen().shows("Changes: 1 Actions: 0"));
    app.press("role:checkbox[Async]")?;
    assert!(
        app.screen()
            .accessibility(Some("role:checkbox[Async]"))?
            .unwrap()
            .busy
    );
    app.press("role:checkbox[Async]")?;
    assert!(app.screen().shows("Changes: 1 Actions: 1"));
    app.press("Finish action")?;
    let state = app
        .screen()
        .accessibility(Some("role:checkbox[Async]"))?
        .unwrap();
    assert!(!state.busy);
    assert_eq!(state.checked, Some(Checked::False));
    app.press("role:checkbox[Async]")?;
    assert!(app.screen().shows("Changes: 1 Actions: 2"));
    let hidden = app
        .screen()
        .accessibility(Some("role:checkbox[Hidden]"))?
        .unwrap();
    assert!(
        hidden
            .description
            .unwrap()
            .contains("Still described. Needs attention")
    );
    assert_eq!(
        app.screen()
            .layout("role:checkbox[Mixed]")?
            .unwrap()
            .bounds
            .size
            .height,
        px(20.)
    );
    assert_eq!(
        app.screen()
            .layout("role:checkbox[Hidden]")?
            .unwrap()
            .bounds
            .size
            .height,
        px(24.)
    );
    Ok(())
}

#[test]
fn declarations_and_value_codec_preserve_upstream_contract() {
    let declarations = nsh_core::element::declarations(&astryx_nsh::registry(), &[]);
    assert!(
        declarations
            .contains("onChange?: ((checked: boolean, event: CheckboxChangeEvent) => void)")
    );
    assert!(declarations.contains(
        "changeAction?: ((checked: boolean, event: CheckboxChangeEvent) => void | Promise<void>)"
    ));
    assert!(declarations.contains("type CheckboxValue = boolean | 'indeterminate'"));
    assert!(declarations.contains("type: InputStatusType"));
    for prop in [
        "isLabelHidden",
        "description",
        "isLoading",
        "isDisabled",
        "htmlName",
        "disabledMessage",
        "isReadOnly",
        "isOptional",
        "isRequired",
        "width",
        "size",
        "onFocus",
        "onBlur",
        "labelIcon",
        "status",
    ] {
        assert!(
            declarations.contains(&format!("{prop}?:")),
            "missing {prop}"
        );
    }
    use nsh_core::element::from_json;
    assert_eq!(
        from_json::<CheckboxValue>(&nsh_core::JsonValue::Bool(true)).unwrap(),
        CheckboxValue::Checked
    );
    assert_eq!(
        from_json::<CheckboxValue>(&nsh_core::JsonValue::String("indeterminate".into())).unwrap(),
        CheckboxValue::Indeterminate
    );
    assert!(from_json::<CheckboxValue>(&nsh_core::JsonValue::String("true".into())).is_err());
}

#[test]
fn semantic_label_icons_render_svg_without_replacing_custom_nodes() -> Result<(), String> {
    let source = r#"
import {mount, signal, Text, View} from 'nsh';
import {Button, CheckboxInput} from 'astryx-nsh/native';
mount(() => {
  const icon = signal('search'), count = signal(0);
  const custom = Text({get children() { return `Custom icon:${count()}`; }});
  return View({children: [
    CheckboxInput({label: 'Semantic icon', value: false, get labelIcon() { return icon(); }}),
    CheckboxInput({label: 'Unknown icon', value: false, labelIcon: 'missing:icon'}),
    CheckboxInput({label: 'Custom icon field', value: false, labelIcon: custom}),
    Button({label: 'Update custom icon', onClick: () => count.update(n => n + 1)}),
    Button({label: 'Remove semantic icon', onClick: () => icon.set('missing:icon')})
  ]});
});
"#;
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::Android;
    config.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("text:Custom icon:0")?;
    assert!(!app.screen().shows("search"));
    assert!(!app.screen().shows("missing:icon"));
    let canvases: Vec<_> = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|node| node.kind == nsh_core::ViewKind::Canvas)
        .collect();
    assert_eq!(
        canvases.len(),
        1,
        "only the recognized semantic name paints an SVG"
    );
    assert_eq!(canvases[0].bounds.size.width, px(16.));
    assert_eq!(canvases[0].bounds.size.height, px(16.));
    app.press("Update custom icon")?;
    app.wait_for("text:Custom icon:1")?;
    app.press("Remove semantic icon")?;
    assert!(!app.screen().shows("missing:icon"));
    assert_eq!(
        app.screen()
            .layout_nodes()
            .into_iter()
            .filter(|node| node.kind == nsh_core::ViewKind::Canvas)
            .count(),
        0
    );
    assert!(app.screen().shows("Custom icon:1"));
    Ok(())
}
