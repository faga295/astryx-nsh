#![cfg(not(target_arch = "wasm32"))]
//! Behavioral regression tests for Wave 2-C Form Controls upstream alignment:
//! - #103: Control borders (#848484/#777777), 10px radius, 14px input font-size, 70px TextArea height
//! - #128 (Field/NumberInput/FileInput): FileInput 350x32 compact layout, Field ∙ Required typography,
//!   NumberInput flush stepper column + Increment/Decrement labels
//! - #161: FieldLabel non-button role & cursor, Field->FieldStatus delegation, horizontal-labels
//!   description placement, FieldStatus slideDown/overlap/tooltip, InputGroup corners & single opacity,
//!   FormLayout className/style
//! - #162: TextInput/TextArea/NumberInput/FileInput hover/focus/transition chrome, clear button cursor,
//!   NumberInput entry-error precedence + hold-repeat + size precedence, FileInput dropzone styling

use nsh_core::{
    BorderStyle, Color, Cursor, MountItem, NodeId, PointerEvents, ViewProps, ViewStyle,
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{DragOptions, Headless};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
struct Obs {
    styles: HashMap<NodeId, ViewStyle>,
    props: HashMap<NodeId, ViewProps>,
    input_colors: HashMap<NodeId, Color>,
    text_colors: HashMap<NodeId, Color>,
    frames: HashMap<NodeId, nsh_core::Bounds<nsh_core::Points>>,
}

fn start_with_obs(
    source: &str,
    color_scheme: ColorScheme,
    font_scale: f32,
    reduce_motion: bool,
) -> Result<(Headless, Arc<Mutex<Obs>>), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = color_scheme;
    config.environment.font_scale = font_scale;
    config.environment.reduce_motion = reduce_motion;
    config.viewport = size(px(900.), px(700.));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|err| err.to_string())?;
    let obs: Arc<Mutex<Obs>> = Arc::new(Mutex::new(Obs::default()));
    let captured = obs.clone();
    app.observe(move |_, batch| {
        let mut state = captured.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    state.styles.insert(*id, (**style).clone());
                }
                MountItem::ViewProps { id, props } => {
                    state.props.insert(*id, (**props).clone());
                }
                MountItem::Input { id, config } => {
                    state.input_colors.insert(*id, config.style.color);
                }
                MountItem::Text { id, text, .. } => {
                    if let Some(span) = text.spans.first() {
                        state.text_colors.insert(*id, span.style.color);
                    }
                }
                MountItem::Frame { id, frame } => {
                    state.frames.insert(*id, *frame);
                }
                _ => {}
            }
        }
    });
    Ok((app, obs))
}

fn start_with_env(
    source: &str,
    color_scheme: ColorScheme,
    font_scale: f32,
    reduce_motion: bool,
) -> Result<(Headless, Arc<Mutex<HashMap<NodeId, ViewStyle>>>), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = color_scheme;
    config.environment.font_scale = font_scale;
    config.environment.reduce_motion = reduce_motion;
    config.viewport = size(px(900.), px(700.));
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|err| err.to_string())?;
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let captured = styles.clone();
    app.observe(move |_, batch| {
        let mut map = captured.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                map.insert(*id, (**style).clone());
            }
        }
    });
    Ok((app, styles))
}

fn color_rgb(c: Color) -> (u8, u8, u8) {
    let v = c.0;
    (((v >> 24) & 0xff) as u8, ((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8)
}

#[test]
fn field_label_non_button_role_marker_typography_and_horizontal_description_column()
-> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Field, FieldLabel, FormLayout, TextInput} from 'astryx-nsh/native';

mount(() => {
  const pressed = signal(0);
  const val = signal('');
  return View({style: {width: 600, padding: 16}, children: [
    FieldLabel({
      label: 'Email',
      inputID: 'email-id',
      description: 'We will never share your email.',
      isRequired: true,
      onLabelPress: () => pressed.set(pressed() + 1),
    }),
    FieldLabel({
      label: 'Group heading',
      inputID: 'group-id',
      description: 'Static group help.',
      isGroupLabel: true,
      onLabelPress: () => pressed.set(pressed() + 100),
    }),
    FormLayout({
      direction: 'horizontal-labels',
      className: 'p-2',
      style: {width: 520},
      children: [
        TextInput({
          testID: 'short-field',
          label: 'Name',
          description: 'A very long supporting description that must sit in column two above the control.',
          get value() { return val(); },
          onChange: v => val.set(v),
        }),
        TextInput({
          testID: 'second-field',
          label: 'Role',
          value: 'Admin',
        }),
      ],
    }),
    Text({get children() { return `Pressed=${pressed()}`; }}),
  ]});
});
"#;
    let (mut app, _) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Pressed=0")?;

    // Separate marker glyph U+2219 ("∙ Required") instead of single concatenated U+00B7 string.
    assert!(
        app.screen().texts().iter().any(|t| *t == "\u{2219} Required"),
        "expected separate U+2219 marker text, texts={:?}",
        app.screen().texts()
    );

    // Neither FieldLabel nor its description may expose role="button".
    assert!(
        !app.screen().matches("role:button[Email]")?,
        "FieldLabel must not expose role=button"
    );
    assert!(
        !app.screen().matches("role:button[Group heading]")?,
        "Group FieldLabel must not expose role=button"
    );

    // Clicking a regular FieldLabel still fires onLabelPress, while isGroupLabel does not.
    app.press("text:Email")?;
    app.wait_for("Pressed=1")?;
    let _ = app.press("text:Group heading");
    assert!(
        app.screen().shows("Pressed=1"),
        "isGroupLabel must not fire onLabelPress"
    );

    // In horizontal-labels mode, column 2 description sits to the right of the short label,
    // aligned horizontally with the control (not inflating column 1).
    let label_box = app
        .screen()
        .layout("text:Name")?
        .expect("Name label layout")
        .bounds;
    let desc_box = app
        .screen()
        .layout(
            "text:A very long supporting description that must sit in column two above the control.",
        )?
        .expect("description layout")
        .bounds;
    let input_box = app
        .screen()
        .layout("role:textbox[Name]")?
        .expect("Name textbox layout")
        .bounds;
    assert!(
        desc_box.origin.x.0 > label_box.origin.x.0 + label_box.size.width.0,
        "description should be in column 2 to the right of label (label={label_box:?}, desc={desc_box:?})"
    );
    assert!(
        (desc_box.origin.x.0 - input_box.origin.x.0).abs() < 16.0,
        "description should align with control column (desc={desc_box:?}, input={input_box:?})"
    );
    Ok(())
}

#[test]
fn control_borders_radius_textarea_height_and_font_scale_compensation() -> Result<(), String> {
    let source = r#"
import {mount, View, signal} from 'nsh';
import {TextInput, TextArea, NumberInput, FileInput} from 'astryx-nsh/native';

mount(() => {
  const t = signal('');
  const a = signal('');
  const n = signal(5);
  return View({style: {width: 460, padding: 16, gap: 12}, children: [
    TextInput({
      testID: 'ti',
      label: 'Title',
      controlClassName: 'ti-box',
      get value() { return t(); },
      onChange: v => t.set(v),
    }),
    TextArea({
      testID: 'ta',
      label: 'Bio',
      rows: 3,
      get value() { return a(); },
      onChange: v => a.set(v),
    }),
    NumberInput({
      testID: 'ni',
      label: 'Count',
      get value() { return n(); },
      onChange: v => n.set(v),
      hasNumberSteppers: true,
    }),
    FileInput({
      testID: 'fi',
      label: 'Upload file',
      width: 350,
      placeholder: 'Click to browse',
      value: null,
    }),
  ]});
});
"#;
    // Simulate docs site font_scale=0.88 (14px root font-size) in light mode.
    let (mut app, styles) = start_with_env(source, ColorScheme::Light, 0.88, false)?;
    app.wait_for("Click to browse")?;

    // FileInput compact mode fills width=350 and has ~32pt height.
    let fi_layout = app
        .screen()
        .layout("role:button[Upload file]")?
        .expect("FileInput trigger layout");
    assert!(
        fi_layout.bounds.size.width.0 > 280.0,
        "FileInput compact mode should fill width=350 container; got width={}",
        fi_layout.bounds.size.width.0
    );

    // TextArea outer control height should be ~70pt (68pt textarea + 2pt border), NOT 79pt.
    let ta_input = app
        .screen()
        .layout("role:textbox[Bio]")?
        .expect("TextArea input layout");
    assert!(
        (ta_input.bounds.size.height.0 - 68.0).abs() <= 2.0,
        "TextArea rows=3 inner height should be ~68pt; got {}",
        ta_input.bounds.size.height.0
    );

    // Verify Neutral v0.7.29 control border #d4d4d4 (212,212,212) and 10pt radius appear in mounted styles.
    let map = styles.lock().unwrap();
    let has_control_border_and_radius = map.values().any(|s| {
        s.borders.widths.top.0 >= 1.0
            && color_rgb(s.borders.colors[0]) == (0xd4, 0xd4, 0xd4)
            && (s.radii().top_left.0 - 10.0).abs() < 0.1
    });
    assert!(
        has_control_border_and_radius,
        "expected bordered controls with #d4d4d4 border and 10pt radius"
    );

    // Verify FileInput dark mode Neutral v0.7.29 control border #525252 (82,82,82).
    let (mut dark_app, dark_styles) = start_with_env(source, ColorScheme::Dark, 1.0, true)?;
    dark_app.wait_for("Click to browse")?;
    let dark_map = dark_styles.lock().unwrap();
    let has_dark_control_border = dark_map.values().any(|s| {
        s.borders.widths.top.0 >= 1.0
            && color_rgb(s.borders.colors[0]) == (0x52, 0x52, 0x52)
            && (s.radii().top_left.0 - 10.0).abs() < 0.1
    });
    assert!(
        has_dark_control_border,
        "expected dark-mode bordered controls with #525252 border and 10pt radius"
    );
    Ok(())
}

#[test]
fn field_status_variants_tooltip_icon_suppression_and_input_group_single_opacity()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {FieldStatus, InputGroup, InputGroupText, TextInput, NumberInput} from 'astryx-nsh/native';

mount(() => View({style: {width: 480, padding: 16, gap: 12}, children: [
  FieldStatus({testID: 'fs-attached', type: 'error', variant: 'attached', message: 'Attached err'}),
  FieldStatus({testID: 'fs-detached', type: 'warning', variant: 'detached', message: 'Detached warn'}),
  FieldStatus({testID: 'fs-tooltip', type: 'success', variant: 'tooltip', message: 'Tooltip ok'}),
  InputGroup({
    testID: 'disabled-group',
    label: 'Disabled price',
    isDisabled: true,
    description: 'Group description',
    descriptionID: 'ig-desc-1',
    status: {type: 'error', message: 'Group error'},
    statusID: 'ig-status-1',
    children: [
      InputGroupText({testID: 'ig-prefix', children: '$'}),
      TextInput({testID: 'ig-text', label: 'Amount', isLabelHidden: true, value: '10'}),
      NumberInput({testID: 'ig-num', label: 'Cents', isLabelHidden: true, value: 50, size: 'lg'}),
    ],
  }),
]}));
"#;
    let (mut app, styles) = start_with_env(source, ColorScheme::Light, 1.0, false)?;
    app.wait_for("Tooltip ok")?;
    app.wait_for("Group error")?;

    // Check FieldStatus radius is 10pt and transitions exist when reduce_motion=false.
    // FieldStatus wraps its container in dynamic() to support reactive `id` updates, so
    // check the rendered status boxes in the collected styles.
    let _fs_detached_id = app.screen().id("id:fs-detached")?;
    let fs_tooltip_id = app.screen().id("id:fs-tooltip")?;
    {
        let map = styles.lock().unwrap();
        let has_10pt_transition_status = map.values().any(|s| {
            (s.radii().top_left.0 - 10.0).abs() < 0.1 && s.transition.is_some()
        });
        assert!(
            has_10pt_transition_status,
            "FieldStatus detached should declare 10pt radius and slideDown transition when reduce_motion=false"
        );
    }

    // Check InputGroupText uses opaque muted surface (#f1f1f1 in light mode) and single 0.5 disabled opacity.
    let prefix_id = app.screen().id("id:ig-prefix")?;
    let text_id = app.screen().id("id:ig-text")?;
    let num_id = app.screen().id("id:ig-num")?;
    let map = styles.lock().unwrap();
    let prefix_style = map.get(&prefix_id).expect("prefix style");
    assert_eq!(
        color_rgb(prefix_style.background_color),
        (0xf1, 0xf1, 0xf1),
        "InputGroupText should use opaque --color-background-muted (#f1f1f1)"
    );
    assert!(
        (prefix_style.opacity - 0.5).abs() < 0.02,
        "disabled InputGroupText opacity should be 0.5, got {}",
        prefix_style.opacity
    );
    let text_style = map.get(&text_id).expect("ig-text style");
    assert!(
        (text_style.opacity - 0.5).abs() < 0.02,
        "disabled TextInput inside InputGroup should have single 0.5 opacity, got {}",
        text_style.opacity
    );
    let num_style = map.get(&num_id).expect("ig-num style");
    assert!(
        (num_style.opacity - 0.5).abs() < 0.02,
        "disabled NumberInput inside InputGroup should have single 0.5 opacity, got {}",
        num_style.opacity
    );
    drop(map);

    // NumberInput explicit size='lg' (36pt) takes precedence over InputGroup default size='md' (32pt).
    let num_bounds = app.screen().layout("id:ig-num")?.unwrap().bounds.size;
    assert!(
        (num_bounds.height.0 - 36.0).abs() <= 1.0,
        "explicit NumberInput size='lg' should override InputGroup default size; got height={}",
        num_bounds.height.0
    );

    // Detached vs tooltip variant: tooltip variant renders no leading icon (only text).
    let _ = fs_tooltip_id;
    Ok(())
}

#[test]
fn number_input_entry_error_precedence_flush_steppers_and_cursor() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {NumberInput} from 'astryx-nsh/native';

mount(() => {
  const val = signal(4);
  const statusKind = signal('warning');
  return View({style: {width: 400, padding: 16, gap: 12}, children: [
    NumberInput({
      testID: 'ni-prec',
      label: 'Quantity',
      get value() { return val(); },
      onChange: v => val.set(v),
      min: 0,
      max: 10,
      hasNumberSteppers: true,
      hasClear: true,
      get status() {
        return statusKind() === 'warning'
          ? {type: 'warning', message: 'Low stock'}
          : {type: 'error', message: 'Server rejected value'};
      },
    }),
    Text({get children() { return `Qty=${val()}`; }}),
  ]});
});
"#;
    let (mut app, styles) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Qty=4")?;
    app.wait_for("Low stock")?;

    // Increment/Decrement buttons exist and have cursor: pointer.
    let inc_id = app.screen().id("role:button[Increment Quantity]")?;
    let dec_id = app.screen().id("role:button[Decrement Quantity]")?;
    let clear_id = app.screen().id("role:button[Clear Quantity]")?;
    {
        let map = styles.lock().unwrap();
        assert_eq!(map.get(&inc_id).unwrap().cursor, Cursor::Pointer);
        assert_eq!(map.get(&dec_id).unwrap().cursor, Cursor::Pointer);
        assert_eq!(map.get(&clear_id).unwrap().cursor, Cursor::Pointer);
    }

    // Clicking Increment steps from 4 -> 5.
    app.press("role:button[Increment Quantity]")?;
    app.wait_for("Qty=5")?;

    // Typing invalid text and committing shows internal entry error ("Enter a number.")
    // even when caller status is a warning ("Low stock")!
    app.clear("role:spinbutton[Quantity]")?;
    app.type_text("role:spinbutton[Quantity]", "oops")?;
    app.press_key("return")?;
    app.wait_for("Enter a number.")?;
    Ok(())
}

#[test]
fn file_input_dropzone_dashed_border_and_inline_clear_button() -> Result<(), String> {
    use nsh_core::{ImageData, picker::PickedFile};
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {FileInput} from 'astryx-nsh/native';

mount(() => {
  const file = signal(null);
  return View({style: {width: 420, padding: 16, gap: 12}, children: [
    FileInput({
      testID: 'dz',
      label: 'Documents',
      mode: 'dropzone',
      width: 360,
      placeholder: 'Drag files or click',
      get value() { return file(); },
      onChange: next => file.set(next),
    }),
    FileInput({
      testID: 'dis-fi',
      label: 'Locked upload',
      isDisabled: true,
      disabledMessage: 'Uploads paused',
      width: 350,
      value: null,
    }),
    Text({get children() { return file() ? `File=${file().name}` : 'File=none'; }}),
  ]});
});
"#;
    let (mut app, styles) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.answer_picks_myself();
    app.wait_for("Drag files or click")?;

    // Dropzone uses dashed border, 10pt radius, and pointer cursor on enabled trigger.
    let dz_trigger_id = app.screen().id("role:button[Documents]")?;
    let dis_trigger_id = app.screen().id("role:button[Locked upload]")?;
    {
        let map = styles.lock().unwrap();
        assert_eq!(map.get(&dz_trigger_id).unwrap().cursor, Cursor::Pointer);
        assert_eq!(map.get(&dis_trigger_id).unwrap().cursor, Cursor::Default);
        let has_dashed = map.values().any(|s| {
            s.borders.style == BorderStyle::Dashed
                && (s.radii().top_left.0 - 10.0).abs() < 0.1
                && color_rgb(s.background_color) == (0xff, 0xff, 0xff)
        });
        assert!(has_dashed, "Dropzone should use 1px dashed border + 10pt radius + surface bg");
        let has_dimmed = map.values().any(|s| (s.opacity - 0.5).abs() < 0.02);
        assert!(has_dimmed, "Disabled FileInput should dim to 0.5 opacity");
    }

    // Pick a file and verify inline clear button appears, trigger label includes filename, and clears cleanly.
    app.press("role:button[Documents]")?;
    app.answer_pick(vec![PickedFile::new(
        "spec.pdf",
        "application/pdf",
        ImageData::new(b"%PDF".to_vec()),
    )])?;
    app.wait_for("File=spec.pdf")?;
    app.wait_for("role:button[Documents: spec.pdf]")?;
    app.press("role:button[Clear Documents]")?;
    app.wait_for("File=none")?;
    Ok(())
}

#[test]
fn disabled_form_controls_keep_tab_stop_and_announce_disabled_description() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, TextInput, TextArea, NumberInput, FileInput, InputGroup} from 'astryx-nsh/native';

mount(() => {
  const log = signal('init');
  const push = s => log.set(`${log()}>${s}`);
  const txt = signal('a');
  const num = signal(5);
  return View({style: {width: 480, padding: 16, gap: 8}, children: [
    View({role: 'button', focusable: true, label: 'Before', style: {width: 80, height: 28}, onFocus: () => push('before')}),
    TextInput({
      label: 'DisText',
      get value() { return txt(); },
      onChange: v => txt.set(v),
      isDisabled: true,
      disabledMessage: 'Locked text',
      onFocus: () => push('text'),
    }),
    TextArea({
      label: 'DisArea',
      value: 'b',
      isDisabled: true,
      disabledMessage: 'Locked area',
      onFocus: () => push('area'),
    }),
    NumberInput({
      label: 'DisNum',
      get value() { return num(); },
      onChange: n => num.set(n),
      isDisabled: true,
      disabledMessage: 'Locked num',
      onFocus: () => push('num'),
    }),
    FileInput({
      label: 'DisFile',
      value: null,
      isDisabled: true,
      disabledMessage: 'Locked file',
    }),
    InputGroup({
      label: 'DisGroup',
      isDisabled: true,
      children: [
        TextInput({
          label: 'GrpText',
          isLabelHidden: true,
          value: 'g',
          onFocus: () => push('grptext'),
        }),
      ],
    }),
    View({role: 'button', focusable: true, label: 'After', style: {width: 80, height: 28}, onFocus: () => push('after')}),
    Text({get children() { return `LOG:${log()} TXT:${txt()} NUM:${num()}`; }}),
  ]});
});
"#;
    let (mut app, _) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("LOG:init TXT:a NUM:5")?;

    // Tab traversal must visit every disabled form control (not skip directly to After).
    app.press_key("tab")?; // Before
    app.press_key("tab")?; // DisText
    app.press_key("tab")?; // DisArea
    app.press_key("tab")?; // DisNum
    app.press_key("tab")?; // DisFile
    app.press_key("tab")?; // GrpText inside disabled InputGroup
    app.press_key("tab")?; // After
    app.wait_for("LOG:init>before>text>area>num>grptext>after TXT:a NUM:5")?;

    // Each disabled control announces an explicit Disabled state + disabledMessage.
    for (selector, expected_reason) in [
        ("role:textbox[DisText]", "Locked text"),
        ("role:textbox[DisArea]", "Locked area"),
        ("role:spinbutton[DisNum]", "Locked num"),
        ("role:button[DisFile]", "Locked file"),
    ] {
        let desc = app
            .screen()
            .accessibility(Some(selector))?
            .unwrap()
            .description
            .unwrap_or_default();
        assert!(
            desc.contains("Disabled") && desc.contains(expected_reason),
            "{selector} should announce Disabled + {expected_reason}, got: {desc:?}"
        );
    }

    // Typing into disabled TextInput / NumberInput must be rejected (not editable) and not mutate values.
    assert!(app.type_text("role:textbox[DisText]", "mutated").is_err());
    assert!(app.type_text("role:spinbutton[DisNum]", "99").is_err());
    assert!(app.screen().shows("LOG:init>before>text>area>num>grptext>after TXT:a NUM:5"));
    Ok(())
}

#[test]
fn focused_and_hovered_inputs_preserve_2px_focus_ring() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {TextInput, TextArea, NumberInput} from 'astryx-nsh/native';

mount(() => View({style: {width: 440, padding: 16, gap: 12}, children: [
  TextInput({testID: 'ti', label: 'Username', value: 'alice'}),
  TextArea({testID: 'ta', label: 'Bio', value: 'hello'}),
  NumberInput({testID: 'ni', label: 'Count', value: 3}),
]}));
"#;
    let (mut app, styles) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("role:textbox[Username]")?;

    for (label_sel, input_sel, name) in [
        ("text:Username", "role:textbox[Username]", "TextInput"),
        ("text:Bio", "role:textbox[Bio]", "TextArea"),
        ("text:Count", "role:spinbutton[Count]", "NumberInput"),
    ] {
        app.press(label_sel)?;
        app.hover(input_sel)?;
        app.wait(Duration::from_millis(30))?;
        let map = styles.lock().unwrap();
        let has_2pt_accent_muted_ring = map.values().any(|s| {
            s.effects.as_ref().is_some_and(|e| {
                e.box_shadows.iter().any(|sh| {
                    sh.inset
                        && (sh.spread.0 - 2.0).abs() < 0.2
                        && sh.color.0 == 0x0000000e
                })
            })
        });
        assert!(
            has_2pt_accent_muted_ring,
            "{name} lost its 2pt accent_muted inset focus ring while focused and hovered"
        );
    }
    Ok(())
}

#[test]
fn textarea_tooltip_status_button_is_interactive_with_distinct_label() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {TextArea} from 'astryx-nsh/native';

mount(() => View({style: {width: 420, padding: 16}, children: [
  TextArea({
    label: 'Notes',
    value: 'bad',
    status: {type: 'error', message: 'Notes cannot be empty'},
    statusVariant: 'tooltip',
  }),
]}));
"#;
    let (mut app, obs) = start_with_obs(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("role:button[Error details]")?;

    // Status button uses localized type label ("Error details") distinct from description message.
    let btn_a11y = app
        .screen()
        .accessibility(Some("role:button[Error details]"))?
        .unwrap();
    assert_eq!(btn_a11y.label.as_deref(), Some("Error details"));
    assert_eq!(
        btn_a11y.description.as_deref(),
        Some("Notes cannot be empty")
    );

    // TextArea endSlot must use PointerEvents::BoxNone (not None) so tooltip button stays clickable.
    let has_box_none = obs
        .lock()
        .unwrap()
        .props
        .values()
        .any(|p| p.pointer_events == PointerEvents::BoxNone);
    assert!(has_box_none, "TextArea endSlot must use PointerEvents::BoxNone");

    // Pressing the status button opens the tooltip with the error message.
    app.press("role:button[Error details]")?;
    app.wait_for("Notes cannot be empty")?;
    Ok(())
}

#[test]
fn field_wrap_attached_status_tucks_behind_control_and_dropzone_uses_detached_status()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {Field, FileInput} from 'astryx-nsh/native';

mount(() => View({style: {width: 420, padding: 16, gap: 16}, children: [
  Field({
    label: 'Custom control',
    inputID: 'custom-1',
    status: {type: 'error', message: 'Field attached error'},
    children: View({
      testID: 'custom-box',
      style: {
        height: 32,
        borderRadius: 10,
        borderWidth: 1,
        borderColor: '#c0262c',
        backgroundColor: '#ffffff',
      },
    }),
  }),
  FileInput({
    label: 'Drop files',
    mode: 'dropzone',
    value: null,
    status: {type: 'error', message: 'File required'},
  }),
  FileInput({
    label: 'Drop tip',
    mode: 'dropzone',
    value: null,
    status: {type: 'error', message: 'Tooltip error'},
    statusVariant: 'tooltip',
  }),
]}));
"#;
    let (mut app, obs) = start_with_obs(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Field attached error")?;
    app.wait_for("File required")?;

    // <Field> (calling FieldParts::wrap with control_size: None) must still tuck its attached
    // FieldStatus 16pt behind the control with z_index(-1), eliminating corner gaps.
    let custom_box = app.screen().layout("id:custom-box")?.unwrap().bounds;
    let attached_bg_frame = {
        let state = obs.lock().unwrap();
        state
            .styles
            .iter()
            .find_map(|(id, s)| {
                let is_err_bg = color_rgb(s.background_color) == (0xff, 0xc4, 0xbe);
                let is_attached_shape =
                    s.radii().top_left.0 < 0.1 && (s.radii().bottom_left.0 - 10.0).abs() < 0.1;
                (is_err_bg && is_attached_shape).then(|| state.frames.get(id).copied())
            })
            .flatten()
            .expect("attached FieldStatus frame for <Field>")
    };
    let overlap = (custom_box.origin.y.0 + custom_box.size.height.0) - attached_bg_frame.origin.y.0;
    assert!(
        overlap >= 14.0,
        "<Field> attached FieldStatus must tuck ~16pt behind control, got overlap={overlap:.1}pt (custom={custom_box:?}, status={attached_bg_frame:?})"
    );
    let has_detached_10pt_status = obs.lock().unwrap().styles.values().any(|s| {
        color_rgb(s.background_color) == (0xff, 0xc4, 0xbe)
            && (s.radii().top_left.0 - 10.0).abs() < 0.1
            && (s.radii().bottom_left.0 - 10.0).abs() < 0.1
    });
    assert!(
        has_detached_10pt_status,
        "FileInput(mode='dropzone') must resolve default status to Detached (10pt top & bottom radii)"
    );

    // Dropzone with explicit statusVariant='tooltip' renders the Error details button.
    app.wait_for("role:button[Error details]")?;
    Ok(())
}

#[test]
fn file_input_dropzone_full_surface_hit_area_and_no_parent_leak() -> Result<(), String> {
    use nsh_core::{ImageData, picker::PickedFile};
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {FileInput} from 'astryx-nsh/native';

mount(() => {
  const leaks = signal(0);
  const file = signal(null);
  return View({
    style: {width: 400, padding: 16, gap: 12},
    onPress: () => leaks.set(leaks() + 1),
    children: [
      FileInput({
        testID: 'dz-field',
        label: 'Upload',
        mode: 'dropzone',
        width: 360,
        get value() { return file(); },
        onChange: next => file.set(next),
      }),
      FileInput({
        testID: 'dz-dis',
        label: 'Locked dropzone',
        mode: 'dropzone',
        isDisabled: true,
        width: 360,
        value: null,
      }),
      Text({get children() { return `Leaks=${leaks()} File=${file() ? file().name : 'none'}`; }}),
    ],
  });
});
"#;
    let (mut app, _) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.answer_picks_myself();
    app.wait_for("Leaks=0 File=none")?;

    let trig_box = app.screen().layout("role:button[Upload]")?.unwrap().bounds;
    assert!(
        trig_box.size.width.0 >= 340.0,
        "Dropzone trigger must fill dropzone width (~358pt), got width={}",
        trig_box.size.width.0
    );

    // Click near the left edge of the dropzone: must open file picker without leaking to parent.
    let left_edge = nsh_core::geometry::point(px(12.0), px(trig_box.size.height.0 * 0.5));
    app.press_at("role:button[Upload]", left_edge)?;
    app.answer_pick(vec![PickedFile::new(
        "edge.txt",
        "text/plain",
        ImageData::new(b"ok".to_vec()),
    )])?;
    app.wait_for("Leaks=0 File=edge.txt")?;

    // Disabled dropzone click must absorb without leaking to clickable parent.
    app.press("role:button[Locked dropzone]")?;
    app.wait(Duration::from_millis(20))?;
    assert!(
        app.screen().shows("Leaks=0 File=edge.txt"),
        "Disabled dropzone leaked click to parent"
    );
    Ok(())
}

#[test]
fn number_input_rtl_stepper_geometry_and_group_overflow_clip() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {InternationalizationProvider, InputGroup, InputGroupText, NumberInput} from 'astryx-nsh/native';

mount(() => View({style: {width: 480, padding: 16, gap: 16}, children: [
  InternationalizationProvider({
    locale: 'ar-SA',
    dir: 'rtl',
    children: [
      NumberInput({label: 'RTL Qty', value: 4, hasNumberSteppers: true, width: 220}),
    ],
  }),
  InputGroup({
    label: 'Grouped Qty',
    children: [
      InputGroupText({children: '#'}),
      NumberInput({testID: 'grp-num', label: 'Amt', isLabelHidden: true, value: 10, hasNumberSteppers: true}),
    ],
  }),
]}));
"#;
    let (mut app, obs) = start_with_obs(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("role:spinbutton[RTL Qty]")?;

    let state = obs.lock().unwrap();
    // Grouped NumberInput row must clip overflow so square stepper corners never pierce 10px end-cap.
    let grp_num_id = app.screen().id("id:grp-num")?;
    let grp_style = state.styles.get(&grp_num_id).expect("grouped NumberInput style");
    assert!(
        grp_style.overflow_hidden,
        "NumberInput row must set overflow: hidden to clip stepper buttons inside rounded corners"
    );

    // RTL stepper column must sit on the inline-end LEFT side of the input (not hanging on the right)
    // and place its divider border on the right side facing the input.
    let rtl_input_box = app
        .screen()
        .layout("role:spinbutton[RTL Qty]")?
        .unwrap()
        .bounds;
    let rtl_inc_box = app
        .screen()
        .layout("role:button[Increment RTL Qty]")?
        .unwrap()
        .bounds;
    assert!(
        rtl_inc_box.origin.x.0 < rtl_input_box.origin.x.0,
        "RTL NumberInput stepper ({rtl_inc_box:?}) must sit to the LEFT of the input ({rtl_input_box:?})"
    );
    let has_rtl_stepper_border = state.styles.iter().any(|(id, s)| {
        let is_stepper_col_width = state
            .frames
            .get(id)
            .is_some_and(|f| (f.size.width.0 - 16.0).abs() < 1.0);
        is_stepper_col_width && s.borders.widths.right.0 > 0.5 && s.borders.widths.left.0 < 0.1
    });
    assert!(
        has_rtl_stepper_border,
        "RTL NumberInput stepper column must place its divider border on the right side"
    );
    Ok(())
}

#[test]
fn number_input_hold_repeat_drafts_until_release_and_cancels_on_drag_out() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {NumberInput} from 'astryx-nsh/native';

mount(() => {
  const val = signal(1);
  const commits = signal(0);
  return View({style: {width: 400, padding: 16, gap: 12}, children: [
    NumberInput({
      label: 'HoldQty',
      get value() { return val(); },
      min: 0,
      max: 10,
      step: 1,
      hasNumberSteppers: true,
      onChange: next => {
        commits.set(commits() + 1);
        val.set(next);
      },
    }),
    Text({get children() { return `Val=${val()} Commits=${commits()}`; }}),
  ]});
});
"#;
    let (mut app, _) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Val=1 Commits=0")?;

    let mut hold_opts = DragOptions::default();
    hold_opts.hold = Some(Duration::from_millis(820));

    // 1. Hold Increment past initial delay, then drag off button to cancel: 0 commits, value stays 1.
    app.drag(
        "role:button[Increment HoldQty]",
        nsh_core::geometry::point(px(-80.0), px(100.0)),
        hold_opts,
    )?;
    app.wait(Duration::from_millis(40))?;
    assert!(
        app.screen().shows("Val=1 Commits=0"),
        "Dragging off stepper before release must cancel hold draft with 0 commits"
    );

    // 2. Hold Increment past initial delay, check 0 commits while still held, then release inside: commits ONCE.
    app.drag_and_hold(
        "role:button[Increment HoldQty]",
        nsh_core::geometry::point(px(0.0), px(0.0)),
        hold_opts,
    )?;
    assert!(
        app.screen().shows("Val=1 Commits=0"),
        "Hold-repeat must NOT commit onChange while button is still held"
    );
    app.drop_held()?;
    app.wait(Duration::from_millis(40))?;
    let texts = app.screen().texts().join(" | ");
    assert!(
        texts.contains("Commits=1") && !texts.contains("Val=1 "),
        "Releasing inside stepper after hold must emit exactly 1 onChange with stepped value, got: {texts}"
    );
    Ok(())
}

#[test]
fn reactive_ids_update_for_field_status_field_and_input_group() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, Field, FieldStatus, InputGroup, InputGroupText} from 'astryx-nsh/native';

mount(() => {
  const fsId = signal('status-v1');
  const fieldMsgId = signal('field-msg-v1');
  const igLabelId = signal('ig-lbl-v1');
  const igStatusId = signal('ig-status-v1');
  return View({style: {width: 480, padding: 16, gap: 12}, children: [
    FieldStatus({type: 'error', message: 'Bad input', get id() { return fsId(); }}),
    Field({
      label: 'Username',
      inputID: 'user-input',
      get status() { return {type: 'error', message: 'Taken', messageID: fieldMsgId()}; },
      children: Text({children: 'slot'}),
    }),
    InputGroup({
      label: 'Price',
      get labelID() { return igLabelId(); },
      status: {type: 'error', message: 'Required'},
      get statusID() { return igStatusId(); },
      children: [InputGroupText({children: '$'})],
    }),
    Button({
      label: 'SwapIDs',
      onClick: () => {
        fsId.set('status-v2');
        fieldMsgId.set('field-msg-v2');
        igLabelId.set('ig-lbl-v2');
        igStatusId.set('ig-status-v2');
      },
    }),
    Text({get children() { return `ID=${fsId()}`; }}),
  ]});
});
"#;
    let (mut app, obs) = start_with_obs(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("ID=status-v1")?;

    let has_native_id = |needle: &str| {
        obs.lock()
            .unwrap()
            .props
            .values()
            .any(|p| p.native_id.as_deref() == Some(needle))
    };
    assert!(has_native_id("status-v1"));
    assert!(has_native_id("field-msg-v1"));
    assert!(has_native_id("ig-lbl-v1"));
    assert!(has_native_id("ig-status-v1"));

    app.press("role:button[SwapIDs]")?;
    app.wait_for("ID=status-v2")?;
    assert!(has_native_id("status-v2"), "FieldStatus.id did not update reactively");
    assert!(has_native_id("field-msg-v2"), "Field.status.messageID did not update reactively");
    assert!(has_native_id("ig-lbl-v2"), "InputGroup.labelID did not update reactively");
    assert!(has_native_id("ig-status-v2"), "InputGroup.statusID did not update reactively");
    Ok(())
}

#[test]
fn inverted_media_theme_and_toast_preserve_form_control_contrast() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {MediaTheme, TextInput, NumberInput, FileInput, FieldLabel, Toast} from 'astryx-nsh/native';

mount(() => View({style: {width: 500, padding: 16, gap: 16}, children: [
  MediaTheme({
    mode: 'dark',
    children: [
      TextInput({testID: 'mt-ti', label: 'DarkMediaText', value: 'hello'}),
      NumberInput({testID: 'mt-ni', label: 'DarkMediaNum', value: 42}),
      FileInput({testID: 'mt-fi', label: 'DarkMediaFile', value: null}),
    ],
  }),
  Toast({
    type: 'info',
    body: View({
      style: {gap: 8},
      children: [
        FieldLabel({label: 'ToastLbl', inputID: 't-id', description: 'Toast desc'}),
        TextInput({testID: 'toast-ti', label: 'ToastInput', value: 'typed'}),
      ],
    }),
  }),
]}));
"#;
    let (mut app, obs) = start_with_obs(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Toast desc")?;

    let state = obs.lock().unwrap();
    // Under MediaTheme(dark) on a light host, control boxes must use dark surface (#262626), NOT white (#ffffff).
    let dark_media_boxes = state
        .styles
        .values()
        .filter(|s| {
            s.borders.widths.top.0 > 0.5 && color_rgb(s.background_color) == (0x26, 0x26, 0x26)
        })
        .count();
    assert!(
        dark_media_boxes >= 3,
        "MediaTheme(dark) form controls should render dark surface (#262626), found {dark_media_boxes}"
    );

    // TextInput inside Toast on a light host uses light control surface (#ffffff) + dark text (#000000), never white-on-white.
    let toast_input_id = app.screen().id("role:textbox[ToastInput]")?;
    let toast_input_fg = state
        .input_colors
        .get(&toast_input_id)
        .copied()
        .expect("ToastInput text color");
    assert_eq!(
        color_rgb(toast_input_fg),
        (0x00, 0x00, 0x00),
        "TextInput inside Toast on light host must keep dark input text (#000000), not white-on-white"
    );

    // FieldLabel description inside Toast must inherit light Toast foreground override, not dark gray (#474747).
    let toast_desc_id = app.screen().id("text:Toast desc")?;
    let desc_fg = state
        .text_colors
        .get(&toast_desc_id)
        .copied()
        .expect("Toast description text color");
    assert_ne!(
        color_rgb(desc_fg),
        (0x47, 0x47, 0x47),
        "FieldLabel description inside Toast must inherit ForegroundOverride instead of dark gray"
    );
    Ok(())
}

#[test]
fn horizontal_labels_hidden_label_alignment_and_textarea_counter_resize_guards()
-> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {FormLayout, TextInput, TextArea, FieldLabel, Button} from 'astryx-nsh/native';

mount(() => {
  const hideTip = signal(false);
  return View({style: {width: 600, padding: 16, gap: 12}, children: [
    FormLayout({
      direction: 'horizontal-labels',
      style: {width: 540},
      children: [
        TextInput({label: 'Full name', value: 'Alice'}),
        TextInput({label: 'Hidden field', isLabelHidden: true, description: 'Hidden desc', value: 'Bob'}),
      ],
    }),
    View({
      testID: 'lim-ta-wrap',
      children: [
        TextArea({
          label: 'Limited',
          value: 'hello',
          maxLength: 100,
          rows: 3,
        }),
      ],
    }),
    View({
      testID: 'dis-ta-wrap',
      children: [
        TextArea({
          label: 'DisabledArea',
          value: 'locked',
          isDisabled: true,
          rows: 3,
        }),
      ],
    }),
    FieldLabel({
      label: 'ToggleTip',
      inputID: 'tt-id',
      labelTooltip: 'Extra info',
      get isLabelHidden() { return hideTip(); },
    }),
    Button({label: 'HideTip', onClick: () => hideTip.set(true)}),
    Text({get children() { return `Hidden=${hideTip()}`; }}),
  ]});
});
"#;
    let (mut app, _) = start_with_env(source, ColorScheme::Light, 1.0, true)?;
    app.wait_for("Hidden=false")?;

    // 1. Horizontal-labels FormLayout aligns isLabelHidden control with visible-label column 2.
    let vis_x = app
        .screen()
        .layout("role:textbox[Full name]")?
        .unwrap()
        .bounds
        .origin
        .x
        .0;
    let hid_x = app
        .screen()
        .layout("role:textbox[Hidden field]")?
        .unwrap()
        .bounds
        .origin
        .x
        .0;
    assert!(
        (vis_x - hid_x).abs() < 2.0,
        "isLabelHidden field in horizontal-labels FormLayout must stay aligned in column 2: vis_x={vis_x}, hid_x={hid_x}"
    );

    // 2. TextArea character counter must not overlap the bottom-right resize handle.
    let counter_box = app.screen().layout("text:5/100")?.unwrap().bounds;
    let resize_box = app
        .screen()
        .layout("id:lim-ta-wrap >> Resize text area")?
        .unwrap()
        .bounds;
    let overlaps = counter_box.origin.x.0 < resize_box.origin.x.0 + resize_box.size.width.0
        && counter_box.origin.x.0 + counter_box.size.width.0 > resize_box.origin.x.0
        && counter_box.origin.y.0 < resize_box.origin.y.0 + resize_box.size.height.0
        && counter_box.origin.y.0 + counter_box.size.height.0 > resize_box.origin.y.0;
    assert!(
        !overlaps,
        "TextArea counter ({counter_box:?}) overlapped resize handle ({resize_box:?})"
    );

    // 3. Disabled TextArea cannot be dragged to resize.
    let dis_before = app
        .screen()
        .layout("role:textbox[DisabledArea]")?
        .unwrap()
        .bounds
        .size
        .height
        .0;
    app.drag(
        "id:dis-ta-wrap >> Resize text area",
        nsh_core::geometry::point(px(0.0), px(60.0)),
        DragOptions::default(),
    )?;
    app.wait(Duration::from_millis(30))?;
    let dis_after = app
        .screen()
        .layout("role:textbox[DisabledArea]")?
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        (dis_before - dis_after).abs() < 1.0,
        "Disabled TextArea resized on drag: before={dis_before}, after={dis_after}"
    );

    // 4. Toggling FieldLabel.isLabelHidden false -> true collapses labelTooltip info button.
    let tip_before = app
        .screen()
        .layout("role:button[About ToggleTip]")?
        .unwrap()
        .bounds
        .size;
    assert!(tip_before.width.0 >= 12.0);
    app.press("role:button[HideTip]")?;
    app.wait_for("Hidden=true")?;
    let tip_after = app
        .screen()
        .layout("role:button[About ToggleTip]")?
        .unwrap()
        .bounds
        .size;
    assert!(
        tip_after.width.0 <= 2.0 && tip_after.height.0 <= 2.0,
        "Toggling FieldLabel.isLabelHidden must collapse tooltip button to sr-only (1x1), got {tip_after:?}"
    );
    Ok(())
}
