#![cfg(not(target_arch = "wasm32"))]
//! Behavioral regression tests for Wave 2-B (#105, #128 CheckboxList, #157, #158, #159).

use astryx_nsh::{
    ButtonElevation, CheckboxChangeHandler, CheckboxInputSize, CheckboxListChangeHandler,
    InputStatus, InputStatusType, MultiSelectionIndicatorState, NodeContent, SliderMark,
    SliderOrientation, SliderValue, SliderValueDisplay, button, button_group, checkbox_indicator,
    checkbox_list, checkbox_list_item, radio_list, radio_list_item, segmented_control,
    segmented_control_item, slider, switch, toggle_button, toggle_button_group, toolbar,
};
use nsh_core::{
    Checked, MountItem, NodeId, ViewStyle,
    geometry::Axis,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

fn desktop_config<C: Component<Props = (), Event = NoEvent>>() -> EngineConfig {
    let mut cfg = EngineConfig::new(windowed_root::<C>());
    cfg.environment.os = Os::Linux;
    cfg.environment.idiom = Idiom::Desktop;
    cfg
}

fn capture_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, ViewStyle>>> {
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let sink = styles.clone();
    app.observe(move |_, batch| {
        let mut map = sink.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    styles
}

#[test]
fn button_group_toggle_and_toolbar_issue_157_behaviors() -> Result<(), String> {
    #[component]
    fn Issue157Scene() -> impl IntoElement {
        let pressed = signal(false);
        let group_clicks = signal(0_i32);
        let tbg_val = signal(None::<astryx_nsh::CollapsibleValue>);

        view()
            .w(px(640.))
            .gap(px(12.))
            .child(
                // Disabled ButtonGroup must keep one focusable Tab stop while blocking activation.
                button_group()
                    .label("Locked actions")
                    .is_disabled(true)
                    .child(
                        button("Locked One")
                            .elevation(ButtonElevation::High)
                            .on_click(move || group_clicks.update(|n| *n += 1)),
                    )
                    .child(
                        button("Locked Two")
                            .elevation(ButtonElevation::High)
                            .on_click(move || group_clicks.update(|n| *n += 1)),
                    ),
            )
            .child(
                // Standalone ToggleButton: pressed switches to semibold without horizontal jitter.
                toggle_button()
                    .label("Notifications")
                    .is_pressed(pressed)
                    .on_pressed_change(Some(astryx_nsh::ToggleChangeHandler::new(
                        move |(next, _)| pressed.set(next),
                    ))),
            )
            .child(
                // ToggleButtonGroup: independent Tab stops (no roving tabindex collapse).
                toggle_button_group()
                    .label("View choices")
                    .value(tbg_val)
                    .on_change(move |next: &Option<astryx_nsh::CollapsibleValue>| {
                        tbg_val.set(next.clone());
                    })
                    .child(
                        toggle_button()
                            .label("Choice A")
                            .value(Some("a".into())),
                    )
                    .child(
                        toggle_button()
                            .label("Choice B")
                            .value(Some("b".into())),
                    ),
            )
            .child(
                // Toolbar with only startContent (omits empty end lane, 16px inline padding, >=28px min-height).
                toolbar()
                    .label("Vertical bar")
                    .orientation(Axis::Vertical)
                    .start_content(Some(NodeContent::new(|| {
                        view()
                            .child(button("Top Act"))
                            .child(button("Bottom Act"))
                    }))),
            )
            .child(text(move || {
                format!("pressed={} clicks={}", pressed.get(), group_clicks.get())
            }))
    }

    let mut app = Headless::start(desktop_config::<Issue157Scene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:button[Notifications]")?;

    // Disabled ButtonGroup keeps a single focusable stop with Disabled description and suppresses activation.
    let locked_one_a11y = app
        .screen()
        .accessibility(Some("role:button[Locked One]"))?
        .expect("Locked One a11y");
    assert!(
        locked_one_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Disabled"),
        "expected focusable-disabled description on first ButtonGroup stop: {:?}",
        locked_one_a11y.description
    );
    // Tab 1 lands on Locked One (the single disabled ButtonGroup stop); Enter/Space are suppressed.
    app.press("role:button[Locked One]")?;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.press_key("space")?;
    assert!(app.screen().shows("pressed=false clicks=0"));

    // Connected ButtonGroup members suppress per-button elevation shadows and carry fast transitions.
    let locked_one_id = app.screen().id("role:button[Locked One]")?;
    let locked_one_style = styles.lock().unwrap().get(&locked_one_id).cloned().unwrap();
    assert!(
        locked_one_style
            .effects
            .as_ref()
            .is_none_or(|e| e.box_shadows.is_empty()),
        "connected ButtonGroup member must not paint its own elevation shadow"
    );
    assert!(
        locked_one_style.transition.is_some(),
        "Button must declare a transition when reduce_motion is false"
    );

    // Tab 2 skips Locked Two and lands directly on Notifications; ToggleButton reserves semibold width.
    let width_before = app
        .screen()
        .layout("role:button[Notifications]")?
        .unwrap()
        .bounds
        .size
        .width
        .0;
    app.press_key("tab")?;
    app.press_key("enter")?;
    app.wait_for("pressed=true clicks=0")?;
    let width_after = app
        .screen()
        .layout("role:button[Notifications]")?
        .unwrap()
        .bounds
        .size
        .width
        .0;
    assert!(
        (width_after - width_before).abs() <= 0.5,
        "ToggleButton width shifted on press: before={width_before}, after={width_after}"
    );

    // ToggleButtonGroup preserves independent Tab stops for each button (Tab 3 -> Choice A, Tab 4 -> Choice B).
    app.press_key("tab")?;
    app.press_key("enter")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:button[Choice A]"))?
            .unwrap()
            .pressed,
        Some(Checked::True),
        "Tab 3 must land on Choice A"
    );
    app.press_key("tab")?;
    app.press_key("enter")?;
    assert_eq!(
        app.screen()
            .accessibility(Some("role:button[Choice B]"))?
            .unwrap()
            .pressed,
        Some(Checked::True),
        "Tab 4 from Choice A must land on Choice B (independent Tab stops in ToggleButtonGroup)"
    );

    // Toolbar exposes visually hidden keyboard navigation hint to assistive technology.
    assert!(
        app.screen()
            .accessibility(Some("role:text[Use Up and Down arrow keys to navigate]"))?
            .is_some(),
        "Toolbar must expose visually hidden keyboard hint"
    );
    Ok(())
}

#[test]
fn switch_checkbox_indicator_and_checkbox_list_issues_128_158() -> Result<(), String> {
    #[component]
    fn Issue158Scene() -> impl IntoElement {
        let sw = signal(false);
        let dis_sw_focused = signal(false);
        let list_vals = signal(vec![SharedString::from("email")]);

        view()
            .w(px(520.))
            .gap(px(12.))
            .child(
                checkbox_indicator()
                    .test_id("cb-ind")
                    .state(MultiSelectionIndicatorState::Checked),
            )
            .child(
                switch()
                    .label("Auto-save")
                    .value(sw)
                    .label_tooltip(Some("Saves drafts every 30 seconds".into()))
                    .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
                        sw.set(next)
                    }))),
            )
            .child(
                switch()
                    .label("Locked toggle")
                    .value(true)
                    .is_disabled(true)
                    .disabled_message(Some("Locked by policy".into()))
                    .on_focus(Some(astryx_nsh::CheckboxFocusHandler::new(move |_| {
                        dis_sw_focused.set(true)
                    }))),
            )
            .child(
                checkbox_list()
                    .label("Notification preferences")
                    .description(Some("Choose how you would like to be notified".into()))
                    .value(move || Some(list_vals.get()))
                    .on_change(Some(CheckboxListChangeHandler::new(move |next| {
                        list_vals.set(next)
                    })))
                    .has_dividers(true)
                    .child(
                        checkbox_list_item()
                            .test_id("item-email")
                            .label(NodeContent::from("Email"))
                            .value(Some("email".into()))
                            .description(Some(NodeContent::from("Weekly digest every Monday"))),
                    )
                    .child(
                        checkbox_list_item()
                            .test_id("item-push")
                            .label(NodeContent::from("Push"))
                            .value(Some("push".into()))
                            .description(Some(NodeContent::from("Instant alerts on your device"))),
                    ),
            )
            .child(text(move || {
                format!(
                    "sw={} dis_focus={} list={}",
                    sw.get(),
                    dis_sw_focused.get(),
                    list_vals.get().join(",")
                )
            }))
    }

    let mut app = Headless::start(desktop_config::<Issue158Scene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:switch[Auto-save]")?;

    // CheckboxIndicator uses Neutral --radius-inner (6px), not 4px.
    let cb_ind_id = app.screen().id("id:cb-ind")?;
    let cb_ind_style = styles.lock().unwrap().get(&cb_ind_id).cloned().unwrap();
    assert_eq!(cb_ind_style.border_radius, px(6.0));

    // Switch labelTooltip renders a trailing interactive info icon button ('About Auto-save'),
    // and clicking it opens the tooltip without toggling the switch.
    app.press("role:button[About Auto-save]")?;
    app.wait_for("Saves drafts every 30 seconds")?;
    assert!(app.screen().shows("sw=false dis_focus=false list=email"));

    // Disabled Switch stays reachable via Tab and exposes disabledMessage.
    app.press("role:switch[Auto-save]")?;
    app.wait_for("sw=true dis_focus=false list=email")?;
    app.press_key("tab")?; // About Auto-save info button
    app.press_key("tab")?; // Locked toggle (disabled switch)
    app.wait_for("sw=true dis_focus=true list=email")?;
    let dis_sw_a11y = app
        .screen()
        .accessibility(Some("role:switch[Locked toggle]"))?
        .unwrap();
    let dis_desc = dis_sw_a11y.description.as_deref().unwrap_or_default();
    assert!(dis_desc.contains("Disabled") && dis_desc.contains("Locked by policy"));

    // CheckboxList: group label is NOT a button; selected row has square corners (0px)
    // and Neutral accent-muted fill (#d4d4d4ff in light mode); row height ~56px; single Tab stop per item.
    assert!(
        app.screen()
            .accessibility(Some("role:button[Notification preferences]"))?
            .is_none(),
        "CheckboxList group label must not have role=button"
    );
    let email_row_id = app.screen().id("id:item-email")?;
    let email_row_style = styles.lock().unwrap().get(&email_row_id).cloned().unwrap();
    assert_eq!(email_row_style.border_radius, px(0.0));
    assert_eq!(email_row_style.background_color.0, 0xd4d4d4ff);
    let email_bounds = app.screen().layout("id:item-email")?.unwrap().bounds;
    assert!(
        email_bounds.size.height.0 >= 54.0 && email_bounds.size.height.0 <= 60.0,
        "CheckboxListItem with description should be ~56px tall, got {}",
        email_bounds.size.height.0
    );

    // Tab from Email checkbox goes directly to Push checkbox in ONE Tab press (no duplicate row Tab stop).
    app.press("role:checkbox[Email]")?;
    app.wait_for("sw=true dis_focus=true list=")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("sw=true dis_focus=true list=push")?;
    Ok(())
}

#[test]
fn radio_list_slider_and_segmented_control_issues_105_159() -> Result<(), String> {
    #[component]
    fn Issue159Scene() -> impl IntoElement {
        let radio_val = signal(SharedString::from("email"));
        let slider_val = signal(SliderValue::Single(50.0));
        let seg_val = signal(SharedString::from("grid"));
        let dis_seg_val = signal(SharedString::from("a"));

        view()
            .w(px(520.))
            .gap(px(14.))
            .child(
                radio_list()
                    .label("Contact channel")
                    .orientation(Axis::Horizontal)
                    .size(CheckboxInputSize::Sm)
                    .value(radio_val)
                    .on_change(move |v: &SharedString| radio_val.set(v.clone()))
                    .child(
                        radio_list_item()
                            .label(NodeContent::from("Email"))
                            .value("email")
                            .description(Some(NodeContent::from("Fastest response"))),
                    )
                    .child(
                        radio_list_item()
                            .label(NodeContent::from("SMS"))
                            .value("sms"),
                    )
                    .child(
                        radio_list_item()
                            .label(NodeContent::from("Push"))
                            .value("push"),
                    ),
            )
            .child(
                radio_list()
                    .label("Locked radio")
                    .value("one")
                    .is_disabled(true)
                    .disabled_message(Some("Plan required".into()))
                    .status(Some(InputStatus {
                        r#type: InputStatusType::Error,
                        message: Some("Selection invalid".into()),
                    }))
                    .child(
                        radio_list_item()
                            .label(NodeContent::from("One"))
                            .value("one")
                            .description(Some(NodeContent::from("Base tier"))),
                    )
                    .child(
                        radio_list_item()
                            .label(NodeContent::from("Two"))
                            .value("two"),
                    ),
            )
            .child(
                slider()
                    .label("Volume")
                    .value(slider_val)
                    .width(Some(px(300.).into()))
                    .value_display(SliderValueDisplay::Text)
                    .marks(vec![
                        SliderMark {
                            value: 0.0,
                            label: Some("Low".into()),
                        },
                        SliderMark {
                            value: 25.0,
                            label: Some("Quarter".into()),
                        },
                        SliderMark {
                            value: 100.0,
                            label: Some("Max".into()),
                        },
                    ])
                    .on_change(move |v: &SliderValue| slider_val.set(*v)),
            )
            .child(
                slider()
                    .label("Vertical gain")
                    .orientation(SliderOrientation::Vertical)
                    .value(SliderValue::Single(50.0))
                    .is_disabled(true)
                    .disabled_message(Some("Hardware locked".into()))
                    .marks(vec![
                        SliderMark {
                            value: 0.0,
                            label: Some("Min".into()),
                        },
                        SliderMark {
                            value: 100.0,
                            label: Some("Top".into()),
                        },
                    ]),
            )
            .child(
                segmented_control()
                    .label("View mode")
                    .value(seg_val)
                    .on_change(move |v: &SharedString| seg_val.set(v.clone()))
                    .child(segmented_control_item().value("grid").label("Grid"))
                    .child(segmented_control_item().value("list").label("List"))
                    .child(segmented_control_item().value("table").label("Table")),
            )
            .child(
                segmented_control()
                    .label("Locked mode")
                    .value(dis_seg_val)
                    .is_disabled(true)
                    .disabled_message(Some("Read-only view".into()))
                    .on_change(move |v: &SharedString| dis_seg_val.set(v.clone()))
                    .child(segmented_control_item().value("a").label("Alpha"))
                    .child(segmented_control_item().value("b").label("Beta")),
            )
            .child(text(move || {
                let sv = match slider_val.get() {
                    SliderValue::Single(v) => v as i64,
                    SliderValue::Range([a, _]) => a as i64,
                };
                format!(
                    "radio={} slider={} seg={} dis_seg={}",
                    radio_val.get(),
                    sv,
                    seg_val.get(),
                    dis_seg_val.get()
                )
            }))
    }

    let mut app = Headless::start(desktop_config::<Issue159Scene>()).map_err(|e| e.to_string())?;
    app.wait_for("radio=email slider=50 seg=grid dis_seg=a")?;

    // RadioList: non-interactive group label, horizontal 20px gap, arrow-key navigation,
    // and combined description + disabledMessage on disabled items.
    assert!(
        app.screen()
            .accessibility(Some("role:button[Contact channel]"))?
            .is_none(),
        "RadioList group label must not have role=button"
    );
    let email_box = app.screen().layout("role:radio[Email]")?.unwrap().bounds;
    let sms_box = app.screen().layout("role:radio[SMS]")?.unwrap().bounds;
    let gap = sms_box.origin.x.0 - (email_box.origin.x.0 + email_box.size.width.0);
    assert!(
        (gap - 20.0).abs() <= 1.5,
        "Horizontal RadioList gap should be 20px, got {gap}"
    );
    let locked_one_desc = app
        .screen()
        .accessibility(Some("role:radio[One]"))?
        .unwrap()
        .description
        .unwrap_or_default();
    assert!(
        locked_one_desc.contains("Base tier") && locked_one_desc.contains("Plan required"),
        "Disabled RadioListItem must preserve both item description and group disabledMessage: {locked_one_desc}"
    );

    // ArrowRight on horizontal RadioList moves selection Email -> SMS.
    app.press("role:radio[Email]")?;
    app.press_key("right")?;
    app.wait_for("radio=sms slider=50 seg=grid dis_seg=a")?;

    // Slider: non-interactive group label, clickable mark snaps to 25, vertical marks render,
    // and disabled thumb exposes disabledMessage.
    assert!(
        app.screen()
            .accessibility(Some("role:button[Volume]"))?
            .is_none(),
        "Slider label must not have role=button"
    );
    assert!(app.screen().shows("Min") && app.screen().shows("Top"));
    app.press("text:Quarter")?;
    app.wait_for("radio=sms slider=25 seg=grid dis_seg=a")?;
    let dis_slider_desc = app
        .screen()
        .accessibility(Some("role:adjustable[Vertical gain]"))?
        .unwrap()
        .description
        .unwrap_or_default();
    assert!(
        dis_slider_desc.contains("Disabled") && dis_slider_desc.contains("Hardware locked"),
        "Disabled Slider thumb should carry Disabled + disabledMessage: {dis_slider_desc}"
    );

    // SegmentedControl: ArrowRight navigates Grid -> List -> Table, and disabled segment blocks changes.
    app.press("role:radio[Grid]")?;
    app.press_key("right")?;
    app.wait_for("radio=sms slider=25 seg=list dis_seg=a")?;
    app.press_key("right")?;
    app.wait_for("radio=sms slider=25 seg=table dis_seg=a")?;
    app.press("role:radio[Beta]")?;
    assert!(app.screen().shows("radio=sms slider=25 seg=table dis_seg=a"));
    let dis_seg_desc = app
        .screen()
        .accessibility(Some("role:radio[Alpha]"))?
        .unwrap()
        .description
        .unwrap_or_default();
    assert!(
        dis_seg_desc.contains("Disabled") && dis_seg_desc.contains("Read-only view"),
        "Disabled SegmentedControlItem should carry Disabled + disabledMessage: {dis_seg_desc}"
    );
    Ok(())
}
