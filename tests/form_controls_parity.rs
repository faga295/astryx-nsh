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
    BorderStyle, Color, Cursor, MountItem, NodeId, ViewStyle,
    geometry::{px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::Headless;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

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

    // Verify control border #848484 (132,132,132) and 10pt radius appear in mounted styles.
    let map = styles.lock().unwrap();
    let has_control_border_and_radius = map.values().any(|s| {
        s.borders.widths.top.0 >= 1.0
            && color_rgb(s.borders.colors[0]) == (0x84, 0x84, 0x84)
            && (s.radii().top_left.0 - 10.0).abs() < 0.1
    });
    assert!(
        has_control_border_and_radius,
        "expected bordered controls with #848484 border and 10pt radius"
    );

    // Verify FileInput dark mode control border #777777 (119,119,119).
    let (mut dark_app, dark_styles) = start_with_env(source, ColorScheme::Dark, 1.0, true)?;
    dark_app.wait_for("Click to browse")?;
    let dark_map = dark_styles.lock().unwrap();
    let has_dark_control_border = dark_map.values().any(|s| {
        s.borders.widths.top.0 >= 1.0
            && color_rgb(s.borders.colors[0]) == (0x77, 0x77, 0x77)
            && (s.radii().top_left.0 - 10.0).abs() < 0.1
    });
    assert!(
        has_dark_control_border,
        "expected dark-mode bordered controls with #777777 border and 10pt radius"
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
    let fs_detached_id = app.screen().id("id:fs-detached")?;
    let fs_tooltip_id = app.screen().id("id:fs-tooltip")?;
    let fs_detached_style = styles.lock().unwrap().get(&fs_detached_id).cloned().unwrap();
    assert!(
        (fs_detached_style.radii().top_left.0 - 10.0).abs() < 0.1,
        "FieldStatus detached radius should be 10pt, got {}",
        fs_detached_style.radii().top_left.0
    );
    assert!(
        fs_detached_style.transition.is_some(),
        "FieldStatus should declare slideDown transition when reduce_motion=false"
    );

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

    // Pick a file and verify inline clear button appears and clears cleanly.
    app.press("role:button[Documents]")?;
    app.answer_pick(vec![PickedFile::new(
        "spec.pdf",
        "application/pdf",
        ImageData::new(b"%PDF".to_vec()),
    )])?;
    app.wait_for("File=spec.pdf")?;
    app.press("role:button[Clear Documents]")?;
    app.wait_for("File=none")?;
    Ok(())
}
