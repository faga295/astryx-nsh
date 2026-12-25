#![cfg(not(target_arch = "wasm32"))]
//! Behavioral regression tests for Wave 2-B (#105, #128 CheckboxList, #157, #158, #159).

use astryx_nsh::{
    ButtonClickHandler, ButtonElevation, ButtonSize, CheckboxChangeHandler, CheckboxInputSize,
    CheckboxListChangeHandler, FieldStatusPlacement, InputStatus, InputStatusType,
    MultiSelectionIndicatorState, NodeContent, SliderMark, SliderOrientation, SliderValue,
    SliderValueDisplay, SwitchLabelPosition, SwitchLabelSpacing, button, button_group,
    checkbox_indicator, checkbox_list, checkbox_list_item, internationalization_provider,
    radio_list, radio_list_item, segmented_control, segmented_control_item, slider, switch,
    toggle_button, toggle_button_group, toolbar,
};
use nsh_core::{
    AccessibilityValue, Checked, Cursor, MountItem, NodeId, ViewStyle,
    geometry::{Axis, Point},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless, TouchAction, TouchPointer, windowed_root};
use std::{
    collections::HashMap,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    time::Duration,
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

    // CheckboxList: group label is NOT a button; selected row uses Neutral radius-element (10px)
    // and Neutral v0.7.29 accent-muted fill (#0000000e in light mode); row height ~56px; single Tab stop per item.
    assert!(
        app.screen()
            .accessibility(Some("role:button[Notification preferences]"))?
            .is_none(),
        "CheckboxList group label must not have role=button"
    );
    let email_row_id = app.screen().id("id:item-email")?;
    let email_row_style = styles.lock().unwrap().get(&email_row_id).cloned().unwrap();
    assert_eq!(email_row_style.border_radius, px(10.0));
    assert_eq!(email_row_style.background_color.0, 0x0000000e);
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

#[test]
fn slider_thumb_drag_coincident_range_aria_bounds_and_pointer_focus() -> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let h_val = signal(SliderValue::Single(50.0));
        let v_val = signal(SliderValue::Single(20.0));
        let range = signal(SliderValue::Range([20.0, 80.0]));
        let coin = signal(SliderValue::Range([50.0, 50.0]));
        let band = signal(SliderValue::Range([30.0, 70.0]));
        view()
            .w(px(360.))
            .gap(px(12.))
            .child(
                slider()
                    .label("Horiz")
                    .value(h_val)
                    .width(Some(px(300.).into()))
                    .on_change(move |v: &SliderValue| h_val.set(*v)),
            )
            .child(
                slider()
                    .label("Vert")
                    .orientation(SliderOrientation::Vertical)
                    .value(v_val)
                    .on_change(move |v: &SliderValue| v_val.set(*v)),
            )
            .child(
                slider()
                    .label("Window")
                    .value(range)
                    .width(Some(px(300.).into()))
                    .on_change(move |v: &SliderValue| range.set(*v)),
            )
            .child(
                slider()
                    .label("Price")
                    .value(coin)
                    .width(Some(px(300.).into()))
                    .marks(vec![
                        SliderMark {
                            value: 0.0,
                            label: Some("Zero".into()),
                        },
                        SliderMark {
                            value: 50.0,
                            label: None,
                        },
                        SliderMark {
                            value: 80.0,
                            label: Some("Eighty".into()),
                        },
                    ])
                    .on_change(move |v: &SliderValue| coin.set(*v)),
            )
            .child(
                slider()
                    .label("Band")
                    .value(band)
                    .min_steps_between_thumbs(5)
                    .step(1.0)
                    .width(Some(px(300.).into()))
                    .on_change(move |v: &SliderValue| band.set(*v)),
            )
            .child(text(move || {
                let h = match h_val.get() {
                    SliderValue::Single(v) => v.round() as i64,
                    _ => -1,
                };
                let v = match v_val.get() {
                    SliderValue::Single(v) => v.round() as i64,
                    _ => -1,
                };
                let (lo, hi) = match range.get() {
                    SliderValue::Range([a, b]) => (a.round() as i64, b.round() as i64),
                    _ => (-1, -1),
                };
                let (c0, c1) = match coin.get() {
                    SliderValue::Range([a, b]) => (a.round() as i64, b.round() as i64),
                    _ => (-1, -1),
                };
                format!("h={h} v={v} win={lo},{hi} coin={c0},{c1}")
            }))
    }
    let mut app = Headless::start(desktop_config::<Scene>()).map_err(|e| e.to_string())?;
    let a11y_values = Arc::new(Mutex::new(HashMap::<NodeId, AccessibilityValue>::new()));
    let val_sink = a11y_values.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewProps { id, props } = item
                && let Some(val) = props.accessibility.value.clone()
            {
                val_sink.lock().unwrap().insert(*id, val);
            }
        }
    });
    app.wait_for("h=50 v=20 win=20,80 coin=50,50")?;

    // Unlabeled tick-only mark (50.0, label: None) must not fabricate visible "50" text.
    assert!(
        !app.screen().shows("50"),
        "Unlabeled SliderMark must not fabricate numeric text: {:?}",
        app.screen().texts()
    );

    // Direct thumb drag on horizontal single, press on vertical single, drag on upper range thumb.
    app.drag(
        "role:adjustable[Horiz]",
        Point::new(px(28.), px(0.)),
        DragOptions::default(),
    )?;
    app.press("role:adjustable[Vert]")?;
    app.drag(
        "role:adjustable[Window, maximum]",
        Point::new(px(28.), px(0.)),
        DragOptions::default(),
    )?;
    app.wait_for("h=60 v=20 win=20,90 coin=50,50")?;

    // Coincident range [50, 50] clicking mark 80 moves upper thumb (not locked on lower thumb),
    // and focuses the moved thumb so ArrowRight increments to 81.
    app.press("text:Eighty")?;
    app.wait_for("h=60 v=20 win=20,90 coin=50,80")?;
    app.press_key("right")?;
    app.wait_for("h=60 v=20 win=20,90 coin=50,81")?;

    // Range ARIA min/max bounds clamped to sibling thumb +/- min_steps_between_thumbs.
    let lo_id = app.screen().id("role:adjustable[Band, minimum]")?;
    let hi_id = app.screen().id("role:adjustable[Band, maximum]")?;
    let vals = a11y_values.lock().unwrap();
    let lo_val = vals.get(&lo_id).expect("min thumb accessibility value");
    let hi_val = vals.get(&hi_id).expect("max thumb accessibility value");
    assert_eq!(lo_val.min, Some(0.0));
    assert_eq!(lo_val.max, Some(65.0));
    assert_eq!(hi_val.min, Some(35.0));
    assert_eq!(hi_val.max, Some(100.0));
    Ok(())
}

#[test]
fn slider_fractional_step_text_display_width_and_rtl_marks_alignment() -> Result<(), String> {
    #[component]
    fn FractionalScene() -> impl IntoElement {
        let val = signal(SliderValue::Single(1.0));
        view()
            .w(px(300.))
            .child(
                slider()
                    .label("Opacity")
                    .min(0.0)
                    .max(1.0)
                    .step(0.05)
                    .value(val)
                    .width(Some(px(300.).into()))
                    .value_display(SliderValueDisplay::Text)
                    .on_change(move |v: &SliderValue| val.set(*v)),
            )
            .child(button("To 0.95").on_click(move || val.set(SliderValue::Single(0.95))))
    }
    let mut app = Headless::start(desktop_config::<FractionalScene>()).map_err(|e| e.to_string())?;
    app.wait_for("role:adjustable[Opacity]")?;
    let x_at_1 = app
        .screen()
        .layout("role:adjustable[Opacity]")?
        .unwrap()
        .bounds
        .origin
        .x
        .0;
    app.press("role:button[To 0.95]")?;
    app.wait_for("0.95")?;
    let x_at_95 = app
        .screen()
        .layout("role:adjustable[Opacity]")?
        .unwrap()
        .bounds
        .origin
        .x
        .0;
    let expected = 0.95 * x_at_1;
    assert!(
        (x_at_95 - expected).abs() <= 1.0,
        "Fractional step valueDisplay=text shifted track width: x_at_1={x_at_1}, x_at_95={x_at_95}, expected={expected}"
    );

    #[component]
    fn RtlMarksScene() -> impl IntoElement {
        internationalization_provider().locale("ar-SA").child(
            view().w(px(300.)).child(
                slider()
                    .label("Volume")
                    .min(0.0)
                    .max(100.0)
                    .value(SliderValue::Single(100.0))
                    .width(Some(px(300.).into()))
                    .value_display(SliderValueDisplay::Text)
                    .marks(vec![
                        SliderMark {
                            value: 0.0,
                            label: Some("Low".into()),
                        },
                        SliderMark {
                            value: 100.0,
                            label: Some("Max".into()),
                        },
                    ]),
            ),
        )
    }
    let mut cfg = desktop_config::<RtlMarksScene>();
    cfg.environment.rtl = true;
    let mut rtl_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    rtl_app.wait_for("text:Max")?;
    let thumb = rtl_app
        .screen()
        .layout("role:adjustable[Volume]")?
        .unwrap()
        .bounds;
    let label = rtl_app.screen().layout("text:Max")?.unwrap().bounds;
    let tc = thumb.origin.x.0 + thumb.size.width.0 / 2.0;
    // Mark labels use `left(THUMB_SIZE / 2 + pos)` + `translate_x(relative(-0.5))`, so
    // `label.origin.x` is the visual center anchor before the CSS transform.
    assert!(
        (label.origin.x.0 - tc).abs() <= 2.0,
        "RTL Max mark misaligned with thumb: label_origin_x={}, thumb_center={tc}",
        label.origin.x.0
    );
    Ok(())
}

#[test]
fn switch_tooltip_sibling_checkbox_list_description_onclick_and_group_field_tooltip()
-> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let sw = signal(false);
        let hidden = signal(false);
        let vals = signal(vec![SharedString::from("email")]);
        let clicks = signal(0_i32);
        view()
            .w(px(420.))
            .gap(px(12.))
            .child(
                switch()
                    .label("Auto-save")
                    .value(sw)
                    .label_tooltip(Some("Saves drafts every 30 seconds".into()))
                    .on_change(Some(CheckboxChangeHandler::new(move |next, _| sw.set(next)))),
            )
            .child(
                checkbox_list()
                    .label("Alerts")
                    .is_label_hidden(hidden)
                    .label_tooltip(Some("Controls notifications".into()))
                    .value(Some(Vec::new()))
                    .status(Some(InputStatus {
                        r#type: InputStatusType::Error,
                        message: Some("Pick at least one".into()),
                    }))
                    .status_variant(FieldStatusPlacement::Tooltip)
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("SMS"))
                            .value(Some("sms".into())),
                    ),
            )
            .child(
                checkbox_list()
                    .label("Locked prefs")
                    .is_disabled(true)
                    .disabled_message(Some("Admin permission required".into()))
                    .value(move || Some(vals.get()))
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Digest"))
                            .value(Some("digest".into()))
                            .description(Some(NodeContent::from("Sent every Friday"))),
                    ),
            )
            .child(
                checkbox_list()
                    .label("Active prefs")
                    .value(move || Some(vals.get()))
                    .on_change(Some(CheckboxListChangeHandler::new(move |next| {
                        vals.set(next)
                    })))
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Email"))
                            .value(Some("email".into()))
                            .description(Some(NodeContent::from("Daily updates")))
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                clicks.update(|n| *n += 1);
                            }))),
                    ),
            )
            .child(button("Hide Label").on_click(move || hidden.set(true)))
            .child(text(move || {
                format!(
                    "sw={} vals={} clicks={}",
                    sw.get(),
                    vals.get().join(","),
                    clicks.get()
                )
            }))
    }
    let mut app = Headless::start(desktop_config::<Scene>()).map_err(|e| e.to_string())?;
    app.wait_for("sw=false vals=email clicks=0")?;

    // Space on Switch's sibling "About Auto-save" info button must NOT toggle the Switch.
    app.press_key("tab")?; // Auto-save switch
    app.press_key("tab")?; // About Auto-save button
    app.press_key("space")?;
    assert!(
        app.screen().shows("sw=false vals=email clicks=0"),
        "Space on Switch info button toggled Switch: {:?}",
        app.screen().texts()
    );

    // wrap_group_field renders FieldStatusPlacement::Tooltip indicator and reactively hides info button.
    let has_status_tip = app
        .screen()
        .accessibility(Some("role:button[Pick at least one]"))?
        .is_some();
    assert!(has_status_tip, "Tooltip status indicator missing in wrap_group_field");
    app.press("role:button[Hide Label]")?;
    let info_after = app
        .screen()
        .layout("role:button[About Alerts]")?
        .unwrap()
        .bounds;
    assert!(
        info_after.size.width.0 <= 2.0,
        "wrap_group_field info button did not reactively hide: {info_after:?}"
    );

    // Disabled CheckboxListItem with description preserves item description, Disabled, AND disabledMessage.
    let digest_desc = app
        .screen()
        .accessibility(Some("role:checkbox[Digest]"))?
        .unwrap()
        .description
        .unwrap_or_default();
    assert!(
        digest_desc.contains("Sent every Friday")
            && digest_desc.contains("Disabled")
            && digest_desc.contains("Admin permission required"),
        "CheckboxListItem description clobbered disabled state: {digest_desc:?}"
    );

    // Direct click on the CheckboxListItem's checkbox box fires onClick AND toggles value once.
    app.press("role:checkbox[Email]")?;
    app.wait_for("sw=false vals= clicks=1")?;
    Ok(())
}

#[test]
fn segmented_control_unmount_lens_toolbar_size_and_disabled_single_opacity() -> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let show_b = signal(true);
        let val = signal(SharedString::from("b"));
        view()
            .w(px(400.))
            .gap(px(12.))
            .child(
                segmented_control()
                    .test_id("seg")
                    .label("View")
                    .value(val)
                    .child(segmented_control_item().value("a").label("Alpha"))
                    .child(when(
                        move || show_b.get(),
                        || segmented_control_item().value("b").label("Beta"),
                    )),
            )
            .child(
                toolbar()
                    .label("Compact")
                    .size(ButtonSize::Sm)
                    .start_content(Some(NodeContent::new(|| {
                        segmented_control()
                            .label("Sub")
                            .value("one")
                            .child(segmented_control_item().value("one").label("One"))
                            .child(segmented_control_item().value("two").label("Two"))
                    }))),
            )
            .child(
                radio_list()
                    .label("Locked radios")
                    .value("r1")
                    .is_disabled(true)
                    .child(
                        radio_list_item()
                            .test_id("dis-radio-item")
                            .label(NodeContent::from("R1"))
                            .value("r1"),
                    ),
            )
            .child(
                checkbox_list()
                    .label("Locked checks")
                    .value(Some(vec!["c1".into()]))
                    .is_disabled(true)
                    .child(
                        checkbox_list_item()
                            .test_id("dis-cb-item")
                            .label(NodeContent::from("C1"))
                            .value(Some("c1".into())),
                    ),
            )
            .child(button("Remove Beta").on_click(move || show_b.set(false)))
    }
    let mut app = Headless::start(desktop_config::<Scene>()).map_err(|e| e.to_string())?;
    let styles = Arc::new(Mutex::new(HashMap::<NodeId, ViewStyle>::new()));
    let children_map = Arc::new(Mutex::new(HashMap::<NodeId, Vec<NodeId>>::new()));
    let (s_sink, c_sink) = (styles.clone(), children_map.clone());
    app.observe(move |_, batch| {
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    s_sink.lock().unwrap().insert(*id, (**style).clone());
                }
                MountItem::Insert { parent, child, .. } => {
                    c_sink.lock().unwrap().entry(*parent).or_default().push(*child);
                }
                MountItem::Remove { id } | MountItem::Delete { id } => {
                    for v in c_sink.lock().unwrap().values_mut() {
                        v.retain(|c| c != id);
                    }
                    s_sink.lock().unwrap().remove(id);
                }
                _ => {}
            }
        }
    });
    app.wait_for("role:radio[Beta]")?;

    // Toolbar(size=Sm) cascades 20px height to descendant SegmentedControl.
    let one_h = app
        .screen()
        .layout("role:radio[One]")?
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        (one_h - 20.0).abs() <= 1.0,
        "SegmentedControl inside Toolbar(size=Sm) should be 20px tall, got {one_h}"
    );

    // Disabled RadioListItem does not compound opacity (row 0.5 * indicator 1.0 == 0.5).
    let radio_row_id = app.screen().id("id:dis-radio-item")?;
    let row_op = styles.lock().unwrap().get(&radio_row_id).unwrap().opacity;
    let circle_id = children_map.lock().unwrap().get(&radio_row_id).unwrap()[0];
    let circle_op = styles.lock().unwrap().get(&circle_id).unwrap().opacity;
    assert!(
        (row_op * circle_op - 0.5).abs() <= 0.05,
        "Disabled RadioListItem compounded opacity: row={row_op}, circle={circle_op}"
    );

    // Unmounting the selected SegmentedControlItem removes the sliding surface lens cleanly.
    let seg_id = app.screen().id("id:seg")?;
    app.press("role:button[Remove Beta]")?;
    app.wait_for_gone("role:radio[Beta]", Duration::from_secs(1))?;
    let stale_lens: Vec<_> = children_map
        .lock()
        .unwrap()
        .get(&seg_id)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|cid| {
            let st = styles.lock().unwrap().get(&cid).cloned()?;
            (st.background_color.0 == 0xffffffff
                && st
                    .effects
                    .as_ref()
                    .is_some_and(|e| !e.box_shadows.is_empty()))
            .then_some((cid, st.transform))
        })
        .collect();
    assert!(
        stale_lens.is_empty(),
        "Ghost lens remained mounted after selected segment unmounted: {stale_lens:?}"
    );
    Ok(())
}

#[test]
fn indicator_provider_bridges_custom_indicators_to_host_controls_and_reacts() -> Result<(), String> {
    let tsx_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/components/indicator.tsx");
    let script = format!(
        "const src = await Bun.file({:?}).text(); \
         const t = new Bun.Transpiler({{ loader: 'tsx', tsconfig: {{ compilerOptions: {{ jsx: 'react', jsxFactory: '__jsx', jsxFragmentFactory: '__frag' }} }} }}); \
         process.stdout.write(t.transformSync(src));",
        tsx_path.to_string_lossy()
    );
    let output = Command::new("bun")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("failed to invoke bun: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "bun transpile failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let transpiled = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
    let body_start = transpiled
        .find("export const defaultIndicators")
        .ok_or_else(|| format!("unexpected indicator.tsx output:\n{transpiled}"))?;
    let inlined = transpiled[body_start..]
        .replace("export const ", "const ")
        .replace("export function ", "function ");

    let js_source = format!(
        r#"
import {{ context, mount, signal, Text, View }} from 'nsh';
import {{
  Button,
  CheckIndicator,
  CheckboxIndicator,
  CheckboxInput,
  NativeIndicatorProvider,
  RadioIndicator,
  RadioList,
  RadioListItem,
}} from 'astryx-nsh/native';

function __jsx(type, props, ...children) {{
  const next = Object.assign({{}}, props || {{}});
  if (children.length === 1) next.children = children[0];
  else if (children.length > 1) next.children = children;
  return type(next);
}}

{inlined}

function ProbeUseIndicator() {{
  const Check = useIndicator('check');
  return Check({{ state: 'checked' }});
}}

mount(() => {{
  const ver = signal('v1');
  return View({{
    style: {{ width: 420, gap: 8 }},
    children: [
      Button({{ label: 'SwapRegistry', onClick: () => ver.set('v2') }}),
      IndicatorProvider({{
        get indicators() {{
          const tag = ver();
          return {{
            check: () => Text({{ children: `CUSTOM_CHECK_${{tag}}` }}),
            checkbox: (p) => Text({{ children: `CUSTOM_CB_${{tag}}_${{p.state}}` }}),
            radio: (p) => Text({{ children: `CUSTOM_RAD_${{tag}}_${{p.state}}` }}),
          }};
        }},
        children: () => View({{
          children: [
            () => ProbeUseIndicator(),
            CheckboxInput({{ label: 'Terms', value: true }}),
            RadioList({{
              label: 'Tier',
              value: 'pro',
              children: [RadioListItem({{ value: 'pro', label: 'Pro' }})],
            }}),
          ],
        }}),
      }}),
    ],
  }});
}});
"#
    );

    let mut cfg = EngineConfig::new(nsh_engine::Bundle::source(js_source));
    cfg.ui_sets = astryx_nsh::package_ui_sets();
    cfg.environment.os = Os::Linux;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
    app.wait_for("CUSTOM_CHECK_v1")?;
    app.wait_for("CUSTOM_CB_v1_checked")?;
    app.wait_for("CUSTOM_RAD_v1_checked")?;

    // Reactive registry update propagates to useIndicator AND native CheckboxInput / RadioList.
    app.press("role:button[SwapRegistry]")?;
    app.wait_for("CUSTOM_CHECK_v2")?;
    app.wait_for("CUSTOM_CB_v2_checked")?;
    app.wait_for("CUSTOM_RAD_v2_checked")?;
    Ok(())
}

#[test]
fn slider_nan_bounds_spurious_change_end_wobble_and_format_value_no_flash() -> Result<(), String> {
    #[component]
    fn RustSliderEdgeScene() -> impl IntoElement {
        let nan_range = signal(SliderValue::Range([20.0, 80.0]));
        let stepped = signal(SliderValue::Single(100.0));
        let changes = signal(0_i32);
        let ends = signal(0_i32);
        let band = signal(SliderValue::Range([50.0, 50.0]));
        view()
            .w(px(340.))
            .gap(px(12.))
            .child(
                slider()
                    .label("Sanitized range")
                    .min(f64::NAN)
                    .max(100.0)
                    .value(nan_range)
                    .on_change(move |v: &SliderValue| nan_range.set(*v)),
            )
            .child(
                slider()
                    .label("Stepped")
                    .min(0.0)
                    .max(100.0)
                    .step(25.0)
                    .value(stepped)
                    .width(Some(px(300.).into()))
                    .on_change(move |v: &SliderValue| {
                        changes.update(|n| *n += 1);
                        stepped.set(*v);
                    })
                    .on_change_end(move |_: &SliderValue| ends.update(|n| *n += 1)),
            )
            .child(
                slider()
                    .label("Band")
                    .min(0.0)
                    .max(100.0)
                    .step(10.0)
                    .value(band)
                    .width(Some(px(300.).into()))
                    .on_change(move |v: &SliderValue| band.set(*v)),
            )
            .child(text(move || {
                let (a, b) = match band.get() {
                    SliderValue::Range([lo, hi]) => (lo.round() as i64, hi.round() as i64),
                    _ => (-1, -1),
                };
                format!("changes={} ends={} band={a},{b}", changes.get(), ends.get())
            }))
    }
    let mut app =
        Headless::start(desktop_config::<RustSliderEdgeScene>()).map_err(|e| e.to_string())?;
    app.wait_for("changes=0 ends=0 band=50,50")?;

    // Non-finite min(NaN) mounts without panicking in f64::clamp.
    assert!(
        app.screen()
            .accessibility(Some("role:adjustable[Sanitized range, minimum]"))?
            .is_some(),
        "Slider with NaN min must sanitize bounds instead of panicking"
    );

    // Sub-step drag & ArrowRight at max must NOT emit spurious ChangeEnd.
    app.drag(
        "role:adjustable[Stepped]",
        Point::new(px(-1.0), px(0.0)),
        DragOptions::default(),
    )?;
    app.press_key("right")?;
    assert!(
        app.screen().shows("changes=0 ends=0 band=50,50"),
        "Spurious ChangeEnd emitted when value did not change: {:?}",
        app.screen().texts()
    );

    // Coincident Range([50, 50]) with -1px sub-step wobble then +84px drag resolves to 50,80.
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "role:adjustable[Band, maximum]".into(),
                position: Some(Point::new(px(10.0), px(10.0))),
            },
            TouchAction::Move {
                position: Point::new(px(9.0), px(10.0)),
            },
            TouchAction::Move {
                position: Point::new(px(94.0), px(10.0)),
            },
            TouchAction::Up,
        ],
    )])?;
    app.wait_for("changes=0 ends=0 band=50,80")?;

    // JS formatValue resolves synchronously without flashing raw unformatted numbers.
    let js_source = r#"
import { mount, signal, View } from 'nsh';
import { Button, Slider } from 'astryx-nsh/native';
mount(() => {
  const val = signal(1.0);
  return View({
    style: { width: 320, gap: 8 },
    children: [
      Slider({
        label: 'Opacity',
        min: 0,
        max: 1,
        step: 0.05,
        width: 300,
        valueDisplay: 'text',
        get value() { return val(); },
        formatValue: (v) => `Opacity: ${Math.round(v * 100)}%`,
        onChange: (next) => val.set(next),
      }),
      Button({ label: 'Step095', onClick: () => val.set(0.95) }),
    ],
  });
});
"#;
    let mut cfg = EngineConfig::new(nsh_engine::Bundle::source(js_source.to_owned()));
    cfg.ui_sets = astryx_nsh::package_ui_sets();
    cfg.environment.os = Os::Linux;
    cfg.environment.idiom = Idiom::Desktop;
    let mut js_app = Headless::start(cfg).map_err(|e| e.to_string())?;
    let observed_texts: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = observed_texts.clone();
    js_app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Text { text, .. } = item {
                sink.lock().unwrap().push(text.text.to_string());
            }
        }
    });
    js_app.wait_for("Opacity: 100%")?;
    observed_texts.lock().unwrap().clear();
    js_app.press("role:button[Step095]")?;
    js_app.wait_for("Opacity: 95%")?;
    let intermediates = observed_texts.lock().unwrap().clone();
    assert!(
        !intermediates.iter().any(|t| t == "0.95"),
        "Slider flashed raw unformatted '0.95': {intermediates:?}"
    );
    Ok(())
}

#[test]
fn switch_start_tooltip_alignment_checkbox_list_space_onclick_end_content_isolation_and_tip_chrome()
-> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let sw = signal(false);
        let vals = signal(vec![SharedString::from("email")]);
        let clicks = signal(0_i32);
        let ro_clicks = signal(0_i32);
        let sub_sw = signal(false);
        view()
            .w(px(400.))
            .gap(px(12.))
            .child(
                switch()
                    .label("Auto-save")
                    .value(sw)
                    .width(Some(px(320.).into()))
                    .label_position(SwitchLabelPosition::Start)
                    .label_spacing(SwitchLabelSpacing::Spread)
                    .label_tooltip(Some("Saves drafts every 30 seconds".into()))
                    .on_change(Some(CheckboxChangeHandler::new(move |next, _| sw.set(next)))),
            )
            .child(
                checkbox_list()
                    .label("Active")
                    .value(move || Some(vals.get()))
                    .on_change(Some(CheckboxListChangeHandler::new(move |next| {
                        vals.set(next)
                    })))
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Email"))
                            .value(Some("email".into()))
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                clicks.update(|n| *n += 1);
                            }))),
                    )
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Notifications"))
                            .value(Some("notif".into()))
                            .description(Some(NodeContent::from("Outer row description")))
                            .end_content(Some(NodeContent::new(move || {
                                switch()
                                    .label("Urgent only")
                                    .is_label_hidden(true)
                                    .value(sub_sw)
                                    .on_change(Some(CheckboxChangeHandler::new(move |next, _| {
                                        sub_sw.set(next)
                                    })))
                            }))),
                    ),
            )
            .child(
                checkbox_list()
                    .label("ReadOnly")
                    .is_read_only(true)
                    .value(Some(vec!["audit".into()]))
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("Audit"))
                            .value(Some("audit".into()))
                            .click_handler(Some(ButtonClickHandler::new(move |_| {
                                ro_clicks.update(|n| *n += 1);
                            }))),
                    ),
            )
            .child(
                checkbox_list()
                    .label("Alerts")
                    .is_label_hidden(true)
                    .value(Some(Vec::new()))
                    .status(Some(InputStatus {
                        r#type: InputStatusType::Error,
                        message: Some("Pick at least one".into()),
                    }))
                    .status_variant(FieldStatusPlacement::Tooltip)
                    .child(
                        checkbox_list_item()
                            .label(NodeContent::from("SMS"))
                            .value(Some("sms".into())),
                    ),
            )
            .child(text(move || {
                format!(
                    "sw={} vals=[{}] clicks={} ro_clicks={} sub_sw={}",
                    sw.get(),
                    vals.get().join(","),
                    clicks.get(),
                    ro_clicks.get(),
                    sub_sw.get()
                )
            }))
    }

    let mut app = Headless::start(desktop_config::<Scene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("sw=false vals=[email] clicks=0 ro_clicks=0 sub_sw=false")?;

    // Switch label_position="start" + label_spacing="spread" places info button right next to label
    // and to the left of the switch track (never detached after the track).
    let label_bounds = app.screen().layout("text:Auto-save")?.unwrap().bounds;
    let info_bounds = app
        .screen()
        .layout("role:button[About Auto-save]")?
        .unwrap()
        .bounds;
    let sw_row_id = app.screen().id("role:switch[Auto-save]")?;
    let track_bounds = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.parent == sw_row_id && n.bounds.size.width == px(40.))
        .expect("40px switch track")
        .bounds;
    let label_right = label_bounds.origin.x.0 + label_bounds.size.width.0;
    assert!(
        info_bounds.origin.x.0 < track_bounds.origin.x.0
            && (info_bounds.origin.x.0 - label_right).abs() <= 16.0,
        "Switch labelTooltip button detached from label: label_right={label_right}, track_x={}, info_x={}",
        track_bounds.origin.x.0,
        info_bounds.origin.x.0
    );

    // Clicking Switch label toggles Switch; pressing Space on sibling info button does NOT toggle Switch.
    app.press("text:Auto-save")?;
    app.wait_for("sw=true vals=[email] clicks=0 ro_clicks=0 sub_sw=false")?;
    app.press_key("tab")?; // About Auto-save
    app.press_key("space")?;
    assert!(app
        .screen()
        .shows("sw=true vals=[email] clicks=0 ro_clicks=0 sub_sw=false"));

    // CheckboxListItem endContent Switch is isolated from parent CheckboxRowInteraction.
    app.press("role:switch[Urgent only]")?;
    app.wait_for("sw=true vals=[email] clicks=0 ro_clicks=0 sub_sw=true")?;

    // Keyboard Space on CheckboxListItem fires onClick in both normal and read-only lists.
    app.press_key("tab")?; // Audit (after Urgent only) -> focus Email explicitly first
    app.press("role:checkbox[Email]")?;
    app.wait_for("sw=true vals=[] clicks=1 ro_clicks=0 sub_sw=true")?;
    app.press_key("space")?;
    app.wait_for("sw=true vals=[email] clicks=2 ro_clicks=0 sub_sw=true")?;
    // Move to ReadOnly Audit via Tab (Email -> Notifications -> Urgent only -> Audit).
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("tab")?;
    app.press_key("space")?;
    app.wait_for("sw=true vals=[email] clicks=2 ro_clicks=1 sub_sw=true")?;

    // wrap_group_field Tooltip status button has Cursor::Pointer and hides when is_label_hidden=true.
    let tip_btn_id = app.screen().id("role:button[Pick at least one]")?;
    let tip_style = styles.lock().unwrap().get(&tip_btn_id).cloned().unwrap_or_default();
    let tip_bounds = app
        .screen()
        .layout("role:button[Pick at least one]")?
        .unwrap()
        .bounds;
    assert_eq!(tip_style.cursor, Cursor::Pointer);
    assert!(
        tip_bounds.size.width.0 <= 2.0,
        "Tooltip status button leaked visible bounds when is_label_hidden=true: {tip_bounds:?}"
    );
    Ok(())
}

#[test]
fn disabled_standalone_buttons_keep_tab_stop_and_disabled_description() -> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let clicks = signal(0_i32);
        let pressed = signal(false);
        view()
            .w(px(420.))
            .gap(px(8.))
            .child(button("Enabled").on_click(move || clicks.update(|n| *n += 1)))
            .child(
                button("Locked")
                    .is_disabled(true)
                    .tooltip(Some("Needs admin".into()))
                    .on_click(move || clicks.update(|n| *n += 1)),
            )
            .child(
                astryx_nsh::icon_button("Icon Locked", NodeContent::from("Locked icon"))
                    .is_disabled(true)
                    .on_click(move || clicks.update(|n| *n += 1)),
            )
            .child(
                toggle_button()
                    .label("Toggle Locked")
                    .is_pressed(pressed)
                    .is_disabled(true)
                    .on_pressed_change(Some(astryx_nsh::ToggleChangeHandler::new(
                        move |(next, _)| pressed.set(next),
                    ))),
            )
            .child(text(move || format!("clicks={} pressed={}", clicks.get(), pressed.get())))
    }

    let mut app = Headless::start(desktop_config::<Scene>()).map_err(|e| e.to_string())?;
    app.wait_for("clicks=0 pressed=false")?;
    app.press_key("tab")?; // Enabled
    app.press_key("tab")?; // Locked
    let locked = app
        .screen()
        .accessibility(Some("role:button[Locked]"))?
        .expect("Locked button a11y");
    let desc = locked.description.unwrap_or_default();
    assert!(desc.contains("Disabled") && desc.contains("Needs admin"), "got {desc}");
    app.press_key("enter")?;
    app.press_key("space")?;
    app.press("role:button[Locked]")?;
    assert!(app.screen().shows("clicks=0 pressed=false"));

    app.press_key("tab")?; // Icon Locked
    assert!(
        app.screen()
            .accessibility(Some("role:button[Icon Locked]"))?
            .is_some()
    );
    app.press_key("tab")?; // Toggle Locked
    let toggle = app
        .screen()
        .accessibility(Some("role:button[Toggle Locked]"))?
        .expect("Toggle Locked a11y");
    assert!(toggle
        .description
        .as_deref()
        .unwrap_or_default()
        .contains("Disabled"));
    app.press_key("enter")?;
    app.press_key("space")?;
    assert!(app.screen().shows("clicks=0 pressed=false"));
    Ok(())
}
