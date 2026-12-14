#![cfg(not(target_arch = "wasm32"))]

use nsh_core::{
    Color, InputConfig, MountItem, NodeId, ViewStyle,
    geometry::{Points, px, size},
    platform::{ColorScheme, Idiom, Os},
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, LayoutNode};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
struct ObservedMount {
    styles: HashMap<NodeId, ViewStyle>,
    inputs: HashMap<NodeId, InputConfig>,
}

fn start_observed(source: &str, dark: bool) -> Result<(Headless, Arc<Mutex<ObservedMount>>), String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = astryx_nsh::package_ui_sets();
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    config.environment.window = size(px(1024.), px(900.));
    config.viewport = size(px(1024.), px(900.));
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    let observed = Arc::new(Mutex::new(ObservedMount::default()));
    let tracked = Arc::clone(&observed);
    app.observe(move |_step, batch| {
        let mut state = tracked.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    state.styles.insert(*id, (**style).clone());
                }
                MountItem::Input { id, config } => {
                    state.inputs.insert(*id, (**config).clone());
                }
                MountItem::Delete { id } => {
                    state.styles.remove(id);
                    state.inputs.remove(id);
                }
                _ => {}
            }
        }
    });
    app.set_viewport(size(px(1024.), px(900.)))?;
    Ok((app, observed))
}

fn descendants_of(nodes: &[LayoutNode], test_id: &str) -> Vec<LayoutNode> {
    let root = nodes
        .iter()
        .find(|n| n.test_id.as_deref() == Some(test_id))
        .unwrap_or_else(|| panic!("missing testID {test_id}"))
        .id;
    let mut members = HashSet::from([root]);
    let mut changed = true;
    while changed {
        changed = false;
        for node in nodes {
            if members.contains(&node.parent) && members.insert(node.id) {
                changed = true;
            }
        }
    }
    nodes
        .iter()
        .filter(|n| members.contains(&n.id))
        .cloned()
        .collect()
}

fn bordered_frames(
    nodes: &[LayoutNode],
    styles: &HashMap<NodeId, ViewStyle>,
    test_id: &str,
) -> Vec<(LayoutNode, ViewStyle)> {
    descendants_of(nodes, test_id)
        .into_iter()
        .filter_map(|node| {
            let style = styles.get(&node.id)?.clone();
            let has_full_border = style.borders.widths.top == px(1.)
                && style.borders.widths.right == px(1.)
                && style.borders.widths.bottom == px(1.)
                && style.borders.widths.left == px(1.);
            has_full_border.then_some((node, style))
        })
        .collect()
}

fn rgb(hex: u32) -> Color {
    Color::rgba(
        ((hex >> 16) & 0xff) as u8,
        ((hex >> 8) & 0xff) as u8,
        (hex & 0xff) as u8,
        0xff,
    )
}

#[test]
fn issue_103_control_borders_and_10px_input_radii_in_light_and_dark_modes() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  CheckboxInput,
  CheckboxList,
  CheckboxListItem,
  DateInput,
  DateRangeInput,
  DateTimeInput,
  Divider,
  FileInput,
  NumberInput,
  RadioList,
  RadioListItem,
  TextArea,
  TextInput,
  TimeInput,
  Tokenizer
} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 960, padding: 16, gap: 8},
  children: [
    View({testID: 'divider-wrap', children: Divider({variant: 'strong'})}),
    View({testID: 'checkbox-wrap', children: CheckboxInput({label: 'Accept', value: false})}),
    View({
      testID: 'checkbox-list-wrap',
      children: CheckboxList({
        label: 'Alerts',
        value: [],
        hasDividers: true,
        children: [
          CheckboxListItem({label: 'Email', value: 'email'}),
          CheckboxListItem({label: 'SMS', value: 'sms'})
        ]
      })
    }),
    View({
      testID: 'radio-wrap',
      children: RadioList({
        label: 'Plan',
        value: 'pro',
        children: [
          RadioListItem({label: 'Free', value: 'free'}),
          RadioListItem({label: 'Pro', value: 'pro'})
        ]
      })
    }),
    View({testID: 'text-input-wrap', children: TextInput({label: 'Name', value: '', placeholder: 'Name'})}),
    View({testID: 'text-input-error-wrap', children: TextInput({label: 'Email', value: '', status: {type: 'error', message: 'Required'}})}),
    View({testID: 'text-area-wrap', children: TextArea({label: 'Notes', value: '', placeholder: 'Notes'})}),
    View({testID: 'number-input-wrap', children: NumberInput({label: 'Quantity', value: 1})}),
    View({testID: 'file-input-wrap', children: FileInput({label: 'Attachment', value: null})}),
    View({testID: 'date-input-wrap', children: DateInput({label: 'Start date'})}),
    View({testID: 'date-range-input-wrap', children: DateRangeInput({label: 'Window'})}),
    View({testID: 'date-time-input-wrap', children: DateTimeInput({label: 'Scheduled'})}),
    View({testID: 'time-input-wrap', children: TimeInput({label: 'Reminder'})}),
    View({testID: 'tokenizer-wrap', children: Tokenizer({label: 'Tags', value: []})})
  ]
}));
"#;

    for (dark, expected_control, expected_divider, expected_error) in [
        (false, rgb(0x848484), rgb(0xd4d4d4), rgb(0x76000c)),
        (true, rgb(0x777777), rgb(0x525252), rgb(0xffaea7)),
    ] {
        let mode = if dark { "dark" } else { "light" };
        let (mut app, observed) = start_observed(source, dark)?;
        app.wait_for("Tags")?;
        app.wait(Duration::from_millis(40))?;

        let nodes = app.screen().layout_nodes();
        let state = observed.lock().unwrap();

        let divider_nodes = descendants_of(&nodes, "divider-wrap");
        assert!(
            divider_nodes.iter().any(|n| {
                state
                    .styles
                    .get(&n.id)
                    .is_some_and(|s| s.background_color == expected_divider)
            }),
            "{mode}: Divider must keep subtle theme::border() ({expected_divider:?})"
        );

        let checkbox_list_nodes = descendants_of(&nodes, "checkbox-list-wrap");
        assert!(
            checkbox_list_nodes.iter().any(|n| {
                state.styles.get(&n.id).is_some_and(|s| {
                    s.borders.widths.bottom == px(1.) && s.borders.colors[2] == expected_divider
                })
            }),
            "{mode}: CheckboxList item divider must keep subtle theme::border()"
        );
        let list_checkbox_frames = bordered_frames(&nodes, &state.styles, "checkbox-list-wrap");
        assert_eq!(
            list_checkbox_frames.len(),
            2,
            "{mode}: expected 2 unchecked checkbox boxes in CheckboxList"
        );
        for (_, style) in &list_checkbox_frames {
            assert_eq!(
                style.borders.colors,
                [expected_control; 4],
                "{mode}: CheckboxList unchecked checkbox must use control_border"
            );
            assert_eq!(style.border_radius, px(6.));
        }

        let checkbox_frames = bordered_frames(&nodes, &state.styles, "checkbox-wrap");
        assert_eq!(checkbox_frames.len(), 1, "{mode}: CheckboxInput border frame");
        assert_eq!(
            checkbox_frames[0].1.borders.colors,
            [expected_control; 4],
            "{mode}: CheckboxInput unchecked border must use control_border"
        );
        assert_eq!(checkbox_frames[0].1.border_radius, px(6.));

        let radio_frames = bordered_frames(&nodes, &state.styles, "radio-wrap");
        assert_eq!(radio_frames.len(), 2, "{mode}: RadioList should have 2 radio circles");
        assert!(
            radio_frames
                .iter()
                .any(|(_, s)| s.borders.colors == [expected_control; 4]),
            "{mode}: unselected RadioListItem must use control_border"
        );

        let error_frames = bordered_frames(&nodes, &state.styles, "text-input-error-wrap");
        assert_eq!(error_frames.len(), 1);
        assert_eq!(
            error_frames[0].1.borders.colors,
            [expected_error; 4],
            "{mode}: error status must override control_border"
        );
        assert_eq!(error_frames[0].1.border_radius, px(10.));

        for (test_id, expected_count) in [
            ("text-input-wrap", 1),
            ("text-area-wrap", 1),
            ("number-input-wrap", 1),
            ("file-input-wrap", 1),
            ("date-input-wrap", 1),
            ("date-range-input-wrap", 1),
            ("date-time-input-wrap", 2),
            ("time-input-wrap", 1),
            ("tokenizer-wrap", 1),
        ] {
            let frames = bordered_frames(&nodes, &state.styles, test_id);
            assert_eq!(
                frames.len(),
                expected_count,
                "{mode}: {test_id} should have {expected_count} bordered input container(s)"
            );
            for (node, style) in &frames {
                assert_eq!(
                    style.borders.colors,
                    [expected_control; 4],
                    "{mode}: {test_id} node {:?} border color must be control_border",
                    node.id
                );
                assert_eq!(
                    style.border_radius,
                    px(10.),
                    "{mode}: {test_id} node {:?} border_radius must be 10px",
                    node.id
                );
            }
        }
    }

    Ok(())
}

#[test]
fn issue_103_native_inputs_and_textarea_keep_14px_font_size_under_ancestor_override()
-> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {
  DateInput,
  DateRangeInput,
  DateTimeInput,
  FileInput,
  NumberInput,
  TextArea,
  TextInput,
  TimeInput,
  Tokenizer
} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 800, padding: 16, gap: 8, fontSize: 18},
  children: [
    View({testID: 'text-input', children: TextInput({label: 'Name', value: 'Alice'})}),
    View({testID: 'text-area', children: TextArea({label: 'Notes', value: 'Hello'})}),
    View({testID: 'number-input', children: NumberInput({label: 'Count', value: 42})}),
    View({testID: 'date-input', children: DateInput({label: 'Date'})}),
    View({testID: 'date-time-input', children: DateTimeInput({label: 'DateTime'})}),
    View({testID: 'time-input', children: TimeInput({label: 'Time'})}),
    View({testID: 'tokenizer', children: Tokenizer({label: 'Tags', value: []})}),
    View({testID: 'file-input', children: FileInput({label: 'File', value: null, placeholder: 'Choose PDF'})}),
    View({testID: 'date-range', children: DateRangeInput({label: 'Range', placeholder: 'Pick range'})})
  ]
}));
"#;

    let (mut app, observed) = start_observed(source, false)?;
    app.wait_for("Pick range")?;
    app.wait(Duration::from_millis(40))?;

    assert_eq!(
        app.screen().span_style("text:Choose PDF")?.font_size,
        px(14.),
        "FileInput label text must stay 14px under ancestor override"
    );
    assert_eq!(
        app.screen().span_style("text:Pick range")?.font_size,
        px(14.),
        "DateRangeInput label text must stay 14px under ancestor override"
    );

    let nodes = app.screen().layout_nodes();
    let state = observed.lock().unwrap();

    for (test_id, expected_inputs) in [
        ("text-input", 1),
        ("text-area", 1),
        ("number-input", 1),
        ("date-input", 1),
        ("date-time-input", 2),
        ("time-input", 1),
        ("tokenizer", 1),
    ] {
        let mounted: Vec<&InputConfig> = descendants_of(&nodes, test_id)
            .into_iter()
            .filter_map(|n| state.inputs.get(&n.id))
            .collect();
        assert_eq!(
            mounted.len(),
            expected_inputs,
            "{test_id}: expected {expected_inputs} native input(s)"
        );
        for config in mounted {
            assert_eq!(
                config.style.font_size,
                px(14.),
                "{test_id}: native input font_size must be 14px"
            );
        }
    }

    Ok(())
}

#[test]
fn issue_103_textarea_outer_box_height_is_70px_with_overlaid_resize_handle() -> Result<(), String> {
    let source = r#"
import {mount, View} from 'nsh';
import {TextArea} from 'astryx-nsh/native';

mount(() => View({
  style: {width: 480, padding: 16},
  children: [
    View({
      testID: 'textarea-wrap',
      style: {width: 400},
      children: TextArea({
        label: 'Description',
        value: '',
        placeholder: 'Enter a description...'
      })
    })
  ]
}));
"#;

    let (mut app, observed) = start_observed(source, false)?;
    app.wait_for("Description")?;
    app.wait(Duration::from_millis(40))?;

    let nodes = app.screen().layout_nodes();
    let state = observed.lock().unwrap();

    let frames = bordered_frames(&nodes, &state.styles, "textarea-wrap");
    assert_eq!(frames.len(), 1, "TextArea should have one bordered outer box");
    let (outer_node, outer_style) = &frames[0];
    assert_eq!(outer_style.border_radius, px(10.));
    assert_eq!(
        outer_node.bounds.size.height,
        Points(70.),
        "TextArea outer box height must be 70px (68px textarea + 2px border), got {:?}",
        outer_node.bounds
    );

    let input_node = descendants_of(&nodes, "textarea-wrap")
        .into_iter()
        .find(|n| state.inputs.get(&n.id).is_some_and(|cfg| cfg.multiline))
        .expect("multiline textarea input node");
    assert_eq!(
        input_node.bounds.size.height,
        Points(68.),
        "TextArea default 3-row input height must be 68px"
    );

    let resize_bounds = app
        .screen()
        .layout("label:Resize text area")?
        .expect("resize handle layout")
        .bounds;
    assert!(
        resize_bounds.origin.y.0 + resize_bounds.size.height.0
            <= outer_node.bounds.origin.y.0 + outer_node.bounds.size.height.0 + 0.5,
        "Resize handle must overlay inside the 70px outer box: handle={resize_bounds:?}, outer={:?}",
        outer_node.bounds
    );

    Ok(())
}

#[test]
fn issue_103_docs_site_root_keeps_default_font_size_for_nsh_font_scale() {
    let css = std::fs::read_to_string("docs/site/src/styles/site.css")
        .expect("read docs/site/src/styles/site.css");
    let root_start = css.find(":root {").expect(":root block");
    let root_end = css[root_start..].find('}').expect("closing brace") + root_start;
    let root_block = &css[root_start..root_end];
    assert!(
        !root_block.contains("font:") && !root_block.contains("font-size:"),
        ":root must not override browser font-size because nsh-platform-web computes fontScale from documentElement"
    );

    let body_start = css.find("body {").expect("body block");
    let body_end = css[body_start..].find('}').expect("closing brace") + body_start;
    let body_block = &css[body_start..body_end];
    assert!(
        body_block.contains("14px/20px"),
        "body should carry the docs 14px/20px typography"
    );
}
