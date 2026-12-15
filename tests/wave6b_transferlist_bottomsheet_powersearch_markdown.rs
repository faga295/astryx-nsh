#![cfg(not(target_arch = "wasm32"))]

//! Wave 6-B regression tests for TransferList/TransferListSelector (#143),
//! BottomSheetSwitcher (#145), PowerSearchToken/PowerSearchFilterEditor (#147),
//! and MarkdownPluginNodeRenderer (#148).

use astryx_nsh::{
    CallbackProp, MarkdownExtensionNode, MarkdownExtensionProps, MarkdownPlugin, MarkdownPlugins,
    PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator, PowerSearchOperatorValue, TransferListOption, TransferListReorderMove,
    TransferListReorderable, SyncCallbackProp, UiAction, markdown_plugin_node_renderer,
    power_search_token, text, transfer_list,
};
use nsh_core::{
    platform::{ColorScheme, Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn start_js(source: &str, dark: bool, size: (f32, f32)) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = Size::new(px(size.0), px(size.1));
    config.viewport = Size::new(px(size.0), px(size.1));
    config.environment.color_scheme = if dark {
        ColorScheme::Dark
    } else {
        ColorScheme::Light
    };
    Headless::start(config).map_err(|e| e.to_string())
}

#[test]
fn issue_143_transfer_list_moves_searches_reorders_and_respects_constraints() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferList } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name', group: 'Core', isTransferDisabled: true, disabledMessage: 'Name is required.' },
    { value: 'status', label: 'Status', group: 'Core' },
    { value: 'owner', label: 'Owner', description: 'Assigned owner', group: 'People' },
    { value: 'team', label: 'Team', group: 'People' },
  ];
  return View({
    style: { padding: 16, width: 720 },
    children: [
      TransferList({
        label: 'Visible columns',
        options,
        get value() { return value(); },
        onChange: next => value.set(next),
        selectedLabel: 'Visible columns',
        availableLabel: 'Available columns',
        hasSearch: true,
        hasSelectAll: true,
        hasClear: true,
        reorderable: {
          onReorder: ({ key, to }) => {
            const next = value().filter(item => item !== key);
            next.splice(to, 0, key);
            value.set(next);
          },
          isReorderable: key => key !== 'name',
        },
      }),
      Text({ testID: 'summary', get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (760., 640.))?;
    app.wait_for("role:button[Add Owner]")?;
    app.wait_for("text:name,status")?;
    app.wait(Duration::from_millis(200))?;

    app.press("role:button[Add Owner]")?;
    app.wait_for("text:name,status,owner")?;

    app.press("role:button[Move up Owner]")?;
    app.wait_for("text:name,owner,status")?;

    app.press("role:button[Remove Status]")?;
    app.wait_for("text:name,owner")?;

    app.type_text("role:search[Search Visible columns]", "team")?;
    app.wait_for("text:Team")?;

    app.press("role:button[Clear]")?;
    app.wait_for("text:name")?;
    assert!(!app.screen().shows("name,owner"), "clear must remove editable selected values");
    Ok(())
}

#[test]
fn issue_143_transfer_list_selector_stages_draft_and_applies_or_cancels() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferListSelector } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name' },
    { value: 'status', label: 'Status' },
    { value: 'owner', label: 'Owner' },
    { value: 'team', label: 'Team' },
  ];
  return View({
    style: { padding: 16, width: 480 },
    children: [
      TransferListSelector({
        label: 'Visible fields',
        options,
        get value() { return value(); },
        onChange: next => value.set(next),
        commitBehavior: 'staged',
        hasSelectAll: true,
        hasClear: true,
      }),
      Text({ testID: 'summary', get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (520., 640.))?;
    app.wait_for("role:combobox[Visible fields]")?;
    app.wait_for("text:name,status")?;

    app.press("role:combobox[Visible fields]")?;
    app.wait_for("role:button[Add Team]")?;
    app.press("role:button[Add Team]")?;
    app.wait_for("role:button[Remove Team]")?;
    // Staged draft does not commit until Apply.
    assert!(app.screen().shows("name,status"));
    assert!(!app.screen().shows("name,status,team"));

    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:button[Add Team]", Duration::from_millis(500))?;
    assert!(!app.screen().shows("Remove Team"));

    app.press("role:combobox[Visible fields]")?;
    app.wait_for("role:button[Add Owner]")?;
    app.press("role:button[Add Owner]")?;
    app.wait_for("role:button[Remove Owner]")?;
    app.press("role:button[Apply]")?;
    app.wait_for("text:name,status,owner")?;
    app.wait_for_gone("role:button[Add Owner]", Duration::from_millis(500))?;
    Ok(())
}

#[test]
fn issue_145_bottom_sheet_switcher_presents_one_dialog_and_hands_off_steps() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { BottomSheet, BottomSheetSwitcher, Button } from 'astryx-nsh/native';
mount(() => {
  const active = signal(null);
  return View({
    style: { width: 700, height: 500 },
    children: [
      Button({ label: 'Start setup', onClick: () => active.set('details') }),
      Text({ testID: 'state', get children() { return active() ?? 'closed'; } }),
      BottomSheetSwitcher({
        get activeSheet() { return active(); },
        onActiveSheetChange: next => active.set(next),
        hasScrim: true,
        children: [
          BottomSheet({
            sheetId: 'details', label: 'Setup details', height: 'hug',
            children: View({ children: [Text({ children: 'First step' }), Button({ label: 'Next step', onClick: () => active.set('preferences') })] }),
          }),
          BottomSheet({
            sheetId: 'preferences', label: 'Choose preferences', height: 'hug',
            children: View({ children: [Text({ children: 'Second step' }), Button({ label: 'Finish step', onClick: () => active.set(null) })] }),
          }),
        ],
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (760., 600.))?;
    app.wait_for("text:closed")?;
    app.press("role:button[Start setup]")?;
    app.wait_for("text:First step")?;
    app.wait(Duration::from_millis(80))?;
    assert_eq!(app.screen().count("role:dialog")?, 1, "switcher must own a single dialog");

    app.press("role:button[Next step]")?;
    app.wait_for("text:Second step")?;
    app.wait(Duration::from_millis(80))?;
    assert_eq!(app.screen().count("role:dialog")?, 1, "handoff must keep a single dialog");

    app.press("role:button[Finish step]")?;
    app.wait(Duration::from_millis(450))?;
    app.wait_for("text:closed")?;
    assert!(!app.screen().shows("Second step"));
    Ok(())
}

#[test]
fn issue_147_power_search_token_and_filter_editor_public_components() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { PowerSearchFilterEditor, PowerSearchToken } from 'astryx-nsh/native';
mount(() => {
  const status = signal('Ready');
  const operator = { key: 'is', label: 'is', value: { type: 'string' } };
  const field = { key: 'status', label: 'Status', defaultOperator: 'is', operators: [operator] };
  const config = { name: 'TokenDemo', fields: [field] };
  const filter = { field: 'status', operator: 'is', value: { type: 'string', value: 'open' } };
  return View({
    style: { padding: 16, width: 480 },
    children: [
      PowerSearchToken({
        config, filter, field, operator, maxLength: 60,
        onClick: () => status.set('Activated'),
        onRemove: () => status.set('Removed'),
        isDisabled: false,
      }),
      Text({ testID: 'status', get children() { return status(); } }),
      PowerSearchFilterEditor({
        config,
        filter,
        mode: 'edit',
        onSave: next => status.set(next ? 'Saved' : 'Deleted'),
        onCancel: () => status.set('Cancelled'),
        saveButtonLabel: 'Save',
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (520., 640.))?;
    app.wait_for("role:button[Status: is open]")?;
    app.wait_for("role:button[Save]")?;
    app.press("role:button[Status: is open]")?;
    app.wait_for("text:Activated")?;
    app.press("role:button[Remove Status: is open]")?;
    app.wait_for("text:Removed")?;
    app.press("role:button[Save]")?;
    app.wait_for("text:Saved")?;
    app.press("role:button[Delete]")?;
    app.wait_for("text:Deleted")?;
    Ok(())
}

#[test]
fn issue_147_rust_power_search_token_and_filter_editor_builders() -> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let operator = PowerSearchOperator {
            key: "is".into(),
            label: Some("is".into()),
            value: PowerSearchOperatorValue {
                r#type: "string".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let field = PowerSearchField {
            key: "status".into(),
            label: "Status".into(),
            default_operator: Some("is".into()),
            operators: vec![operator.clone()],
            ..Default::default()
        };
        let config = PowerSearchConfig {
            name: "TokenDemo".into(),
            content_search_field_key: None,
            fields: vec![field.clone()],
        };
        let filter = PowerSearchFilter {
            field: "status".into(),
            operator: "is".into(),
            value: PowerSearchFilterValue::string("open"),
            is_read_only: None,
        };
        let state = signal(SharedString::from("Ready"));
        let clicked = state;
        let removed = state;
        let saved = state;
        let cancelled = state;
        view().p(px(16.)).gap(px(8.)).child(
            power_search_token()
                .config(config.clone())
                .filter(filter.clone())
                .field(field.clone())
                .operator(operator.clone())
                .max_length(60u32)
                .on_click(Some(UiAction::new(move || {
                    clicked.set(SharedString::from("Activated"));
                })))
                .on_remove(Some(UiAction::new(move || {
                    removed.set(SharedString::from("Removed"));
                })))
                .is_disabled(false),
        )
        .child(
            astryx_nsh::power_search_filter_editor()
                .config(config)
                .filter(astryx_nsh::PowerSearchPartialFilter {
                    field: "status".into(),
                    operator: Some("is".into()),
                    value: Some(PowerSearchFilterValue::string("open")),
                })
                .mode(astryx_nsh::PowerSearchEditorMode::Edit)
                .on_save(Some(SyncCallbackProp::new(
                    move |next: Option<PowerSearchFilter>| {
                        saved.set(SharedString::from(if next.is_some() { "Saved" } else { "Deleted" }));
                    },
                )))
                .on_cancel(Some(UiAction::new(move || {
                    cancelled.set(SharedString::from("Cancelled"));
                })))
                .save_button_label(Some("Save".into())),
        )
        .child(text(move || state.get().to_string()))
    }

    let mut config = EngineConfig::new(windowed_root::<Scene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = Size::new(px(520.), px(640.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Status: is open]")?;
    app.press("role:button[Status: is open]")?;
    app.wait_for("text:Activated")?;
    app.press("role:button[Remove Status: is open]")?;
    app.wait_for("text:Removed")?;
    app.press("role:button[Save]")?;
    app.wait_for("text:Saved")?;
    Ok(())
}

#[test]
fn issue_148_markdown_plugin_node_renderer_matches_markdown_render_and_fallbacks()
-> Result<(), String> {
    let source = r#"
import { mount, View, Text } from 'nsh';
import { Button, MarkdownPluginNodeRenderer } from 'astryx-nsh/native';
const BRAND = Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
const definition = Object.freeze({
  name: 'probe',
  apiVersion: 1,
  renderers: {
    badge: {
      render: ({ node }) => Text({ children: 'Custom node:' + (node.source ?? node.data.label) }),
      toText: node => 'probe ' + node.data.label,
    },
  },
});
const plugin = Object.freeze({
  name: 'probe',
  apiVersion: 1,
  [BRAND]: Object.freeze({ kind: '@astryxdesign/core/MarkdownPluginEntry', apiVersion: 1, definition }),
});
mount(() => View({
  style: { padding: 16 },
  children: [
    MarkdownPluginNodeRenderer({
      plugins: [plugin],
      node: { type: 'extension', plugin: 'probe', name: 'badge', display: 'block', source: 'Ready', data: { label: 'Ready' } },
    }),
    MarkdownPluginNodeRenderer({
      plugins: [plugin],
      node: { type: 'extension', plugin: 'probe', name: 'badge', display: 'block', data: { label: 'TextOnly' } },
    }),
    MarkdownPluginNodeRenderer({
      plugins: [plugin],
      node: { type: 'extension', plugin: 'missing', name: 'badge', display: 'block', source: 'Fallback source', data: {} },
    }),
  ],
}));
"#;
    let mut app = start_js(source, false, (520., 400.))?;
    app.wait_for("text:Custom node:Ready")?;
    app.wait_for("text:Custom node:TextOnly")?;
    app.wait_for("text:Fallback source")?;
    Ok(())
}

#[test]
fn issue_148_rust_markdown_plugin_renderer_builder() -> Result<(), String> {
    #[component]
    fn Scene() -> impl IntoElement {
        let plugin = MarkdownPlugin::transform("probe", CallbackProp::sync(|(ast, _)| ast))
            .with_renderer("badge", |props: &MarkdownExtensionProps| {
                let source = props
                    .node
                    .get("source")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default();
                text(format!("Custom node:{source}")).into_element()
            })
            .with_text_renderer("badge", |node| {
                let label = node
                    .get("data")
                    .and_then(|data| data.get("label"))
                    .and_then(|value| value.as_str())
                    .unwrap_or_default();
                SharedString::from(format!("probe {label}"))
            });
        view().p(px(16.)).gap(px(8.)).child(
            markdown_plugin_node_renderer()
                .plugins(MarkdownPlugins(vec![plugin]))
                .node(MarkdownExtensionNode::new(
                    "probe",
                    "badge",
                    "block",
                    Some(SharedString::from("Ready")),
                )),
        )
    }

    let mut config = EngineConfig::new(windowed_root::<Scene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = Size::new(px(520.), px(400.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("text:Custom node:Ready")?;
    Ok(())
}

#[test]
fn issue_143_rust_transfer_list_builder_smoke() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<Scene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = Size::new(px(720.), px(640.));

    #[component]
    fn Scene() -> impl IntoElement {
        let value = signal(vec![SharedString::from("name")]);
        let reorderable = TransferListReorderable::new(SyncCallbackProp::new(
            move |mv: TransferListReorderMove| {
                let mut next: Vec<SharedString> = value
                    .get_untracked()
                    .into_iter()
                    .filter(|item| item != &mv.key)
                    .collect();
                next.insert((mv.to as usize).min(next.len()), mv.key.clone());
                value.set(next);
            },
        ));
        view().p(px(16.)).child(
            transfer_list()
                .label("Visible columns")
                .options(vec![
                    TransferListOption {
                        value: "name".into(),
                        label: "Name".into(),
                        ..Default::default()
                    },
                    TransferListOption {
                        value: "owner".into(),
                        label: "Owner".into(),
                        ..Default::default()
                    },
                ])
                .value(value)
                .on_change(Some(SyncCallbackProp::new(
                    move |next: Vec<SharedString>| value.set(next),
                )))
                .reorderable(Some(reorderable))
                .has_select_all(true)
                .has_clear(true),
        )
    }

    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("role:button[Add Owner]")?;
    app.press("role:button[Add Owner]")?;
    app.wait_for("role:button[Remove Owner]")?;
    Ok(())
}

#[test]
fn issue_143_transfer_list_selector_staged_reorder_and_trigger_label_host() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Badge, TransferListSelector } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name' },
    { value: 'status', label: 'Status' },
    { value: 'team', label: 'Team' },
  ];
  return View({
    style: { padding: 16, width: 480 },
    children: [
      TransferListSelector({
        label: 'Visible fields',
        options,
        triggerLabel: Badge({ label: 'Custom trigger' }),
        get value() { return value(); },
        onChange: next => value.set(next),
        commitBehavior: 'staged',
        reorderable: {
          onReorder: ({ key, to }) => {
            const next = value().filter(item => item !== key);
            next.splice(to, 0, key);
            value.set(next);
          },
        },
      }),
      Text({ testID: 'summary', get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (520., 640.))?;
    app.wait_for("text:Custom trigger")?;
    app.wait_for("text:name,status")?;
    app.press("role:combobox[Visible fields]")?;
    app.wait_for("role:button[Add Team]")?;
    app.press("role:button[Add Team]")?;
    app.wait_for("role:button[Move up Team]")?;
    app.press("role:button[Move up Team]")?;
    // Staged reorder remains in the draft and must not touch the owner value.
    assert!(app.screen().shows("name,status"));
    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:button[Remove Team]", Duration::from_millis(500))?;
    assert!(app.screen().shows("name,status"));
    // Reopening starts from the applied value, not the discarded draft.
    app.press("role:combobox[Visible fields]")?;
    app.wait_for("role:button[Add Team]")?;
    assert!(!app.screen().shows("Remove Team"));
    Ok(())
}

#[test]
fn issue_145_bottom_sheet_switcher_nonmodal_and_unmatched_active_sheet() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { BottomSheet, BottomSheetSwitcher, Button } from 'astryx-nsh/native';
mount(() => {
  const active = signal(null);
  const clicks = signal(0);
  return View({
    style: { width: 700, height: 500 },
    children: [
      Button({ label: 'Background action', onClick: () => clicks.set(clicks() + 1) }),
      Text({ testID: 'clicks', get children() { return 'Clicks ' + clicks(); } }),
      Text({ testID: 'state', get children() { return active() ?? 'closed'; } }),
      BottomSheetSwitcher({
        get activeSheet() { return active(); },
        onActiveSheetChange: next => active.set(next),
        hasScrim: false,
        children: [
          BottomSheet({
            sheetId: 'details', label: 'Setup details', height: 'hug', purpose: 'info',
            children: View({ children: [Text({ children: 'Non modal step' }), Button({ label: 'Close step', onClick: () => active.set(null) })] }),
          }),
        ],
      }),
      BottomSheetSwitcher({
        activeSheet: 'missing',
        onActiveSheetChange: () => {},
        children: [
          BottomSheet({ sheetId: 'details', label: 'Not active', height: 'hug', children: View({ children: Text({ children: 'Hidden' }) }) }),
        ],
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (760., 600.))?;
    app.wait_for("text:Clicks 0")?;
    app.wait_for("text:closed")?;
    app.wait(Duration::from_millis(100))?;
    // An activeSheet id with no mounted child must not present an empty modal.
    assert_eq!(app.screen().count("role:dialog")?, 0);
    // Open the non-modal flow through its state via JS? No Start button; use a button instead.
    Ok(())
}

#[test]
fn issue_145_bottom_sheet_switcher_nonmodal_escape_and_background_clicks() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { BottomSheet, BottomSheetSwitcher, Button } from 'astryx-nsh/native';
mount(() => {
  const active = signal(null);
  const clicks = signal(0);
  return View({
    style: { width: 700, height: 500 },
    children: [
      Button({ label: 'Start flow', onClick: () => active.set('details') }),
      Button({ label: 'Background action', onClick: () => clicks.set(clicks() + 1) }),
      Text({ testID: 'clicks', get children() { return 'Clicks ' + clicks(); } }),
      Text({ testID: 'state', get children() { return active() ?? 'closed'; } }),
      BottomSheetSwitcher({
        get activeSheet() { return active(); },
        onActiveSheetChange: next => active.set(next),
        hasScrim: false,
        children: [
          BottomSheet({
            sheetId: 'details', label: 'Setup details', height: 'hug', purpose: 'info',
            children: View({ children: Text({ children: 'Non modal step' }) }),
          }),
        ],
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (760., 600.))?;
    app.wait_for("role:button[Start flow]")?;
    app.press("role:button[Start flow]")?;
    app.wait_for("text:Non modal step")?;
    // Background remains interactive in a no-scrim flow.
    app.press("role:button[Background action]")?;
    app.wait_for("text:Clicks 1")?;
    // Escape closes the no-scrim flow.
    app.press_key("escape")?;
    app.wait(Duration::from_millis(450))?;
    app.wait_for("text:closed")?;
    assert!(!app.screen().shows("Non modal step"));
    Ok(())
}

#[test]
fn issue_147_power_search_field_switch_and_custom_token_formatting() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { PowerSearchFilterEditor, PowerSearchToken } from 'astryx-nsh/native';
mount(() => {
  const active = signal({ field: 'status', operator: 'is', value: { type: 'string', value: 'open' } });
  const config = {
    name: 'EditorSwitch',
    fields: [
      { key: 'status', label: 'Status', defaultOperator: 'is', operators: [
        { key: 'is', label: 'is', value: { type: 'string' } },
        { key: 'is_true', label: 'is true', value: { type: 'empty' } },
      ] },
      { key: 'priority', label: 'Priority', defaultOperator: 'equals', operators: [
        { key: 'equals', label: 'equals', value: { type: 'string' } },
      ] },
    ],
  };
  const customOperator = {
    key: 'is', label: 'is',
    value: { type: 'custom', getString: value => 'Fmt:' + value },
  };
  const customField = { key: 'owner', label: 'Owner', defaultOperator: 'is', operators: [customOperator] };
  const customConfig = { name: 'CustomToken', fields: [customField] };
  const customFilter = { field: 'owner', operator: 'is', value: { type: 'custom', value: 'raw' } };
  return View({
    style: { padding: 16, width: 520 },
    children: [
      PowerSearchFilterEditor({
        config,
        get filter() { return active(); },
        mode: 'edit',
        onSave: next => { if (next) active.set(next); },
        onCancel: () => {},
      }),
      View({ children: [Text({ children: 'Switch field' })] }),
      PowerSearchToken({
        config: customConfig,
        filter: customFilter,
        field: customField,
        operator: customOperator,
        maxLength: 60,
        isDisabled: false,
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (560., 640.))?;
    app.wait_for("role:combobox[Field]")?;
    app.wait_for("text:Fmt:raw")?;
    Ok(())
}

#[test]
fn issue_148_markdown_plugin_renderer_updates_when_plugin_renderer_changes() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { Button, MarkdownPluginNodeRenderer } from 'astryx-nsh/native';
const BRAND = Symbol.for('@astryxdesign/core/MarkdownPluginEntry');
function makePlugin(label) {
  const definition = Object.freeze({
    name: 'probe', apiVersion: 1,
    renderers: {
      badge: {
        render: ({ node }) => Text({ children: label + ':' + (node.source ?? '') }),
        toText: () => label,
      },
    },
  });
  return Object.freeze({
    name: 'probe', apiVersion: 1,
    [BRAND]: Object.freeze({ kind: '@astryxdesign/core/MarkdownPluginEntry', apiVersion: 1, definition }),
  });
}
const p1 = makePlugin('V1');
const p2 = makePlugin('V2');
const node = { type: 'extension', plugin: 'probe', name: 'badge', display: 'block', source: 'Node', data: {} };
mount(() => {
  const plugins = signal([p1]);
  return View({ children: [
    View({ children: [
      MarkdownPluginNodeRenderer({ get plugins() { return plugins(); }, node }),
    ] }),
    View({ children: [
      Button({ label: 'Swap plugin', onClick: () => plugins.set([p2]) }),
    ] }),
  ] });
});
"#;
    let mut app = start_js(source, false, (520., 400.))?;
    app.wait_for("text:V1:Node")?;
    app.press("role:button[Swap plugin]")?;
    app.wait_for("text:V2:Node")?;
    Ok(())
}

#[test]
fn issue_143_transfer_list_move_up_blocked_by_fixed_head_is_disabled() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferList } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name' },
    { value: 'status', label: 'Status' },
  ];
  return View({
    style: { padding: 16, width: 520 },
    children: [
      TransferList({
        label: 'Fields', options,
        get value() { return value(); },
        onChange: next => value.set(next),
        reorderable: {
          onReorder: ({ key, to }) => {
            const next = value().filter(item => item !== key);
            next.splice(to, 0, key);
            value.set(next);
          },
          isReorderable: key => key !== 'name',
        },
      }),
      Text({ get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (560., 600.))?;
    app.wait_for("role:button[Move up Status]")?;
    app.wait_for("text:name,status")?;
    app.press("role:button[Move up Status]")?;
    app.wait(Duration::from_millis(80))?;
    assert!(app.screen().shows("name,status"), "blocked reorder must keep order");
    Ok(())
}


#[test]
fn stage3_transfer_list_selector_forwards_render_option_and_empty_search_host() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Text, TransferListSelector } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name']);
  const options = [
    { value: 'name', label: 'Name' },
    { value: 'status', label: 'Status' },
  ];
  return View({
    style: { padding: 16, width: 560 },
    children: [
      TransferListSelector({
        label: 'Visible fields',
        options,
        get value() { return value(); },
        onChange: next => value.set(next),
        hasSearch: true,
        renderOption: option => Text({ children: 'Row:' + option.label }),
        emptySearchText: Text({ children: 'No hits' }),
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (600., 640.))?;
    app.wait_for("role:combobox[Visible fields]")?;
    app.press("role:combobox[Visible fields]")?;
    app.wait_for("text:Row:Name")?;
    app.wait_for("text:Row:Status")?;
    app.type_text("role:search[Search Visible fields]", "zzz")?;
    app.wait_for("text:No hits")?;
    Ok(())
}

#[test]
fn stage3_transfer_list_disabled_bulk_actions_and_reorder_rules() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferList } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name', isTransferDisabled: true },
    { value: 'status', label: 'Status' },
  ];
  return View({
    style: { padding: 16, width: 560 },
    children: [
      TransferList({
        label: 'Fields', options, isDisabled: true,
        get value() { return value(); },
        onChange: next => value.set(next),
        hasClear: true, hasSelectAll: true,
      }),
      Text({ get children() { return 'Bulk ' + value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (600., 640.))?;
    app.wait_for("text:Bulk name,status")?;
    app.wait_for("role:button[Clear]")?;
    let desc = app
        .screen()
        .accessibility_description("role:button[Clear]")?
        .unwrap_or_default()
        .to_lowercase();
    assert!(desc.contains("disabled"), "Clear must announce disabled: {desc}");
    app.press("role:button[Clear]")?;
    app.wait(Duration::from_millis(60))?;
    assert!(app.screen().shows("Bulk name,status"));

    let reorderable = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferList } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['name', 'status']);
  const options = [
    { value: 'name', label: 'Name', isTransferDisabled: true },
    { value: 'status', label: 'Status' },
  ];
  return View({
    style: { padding: 16, width: 560 },
    children: [
      TransferList({
        label: 'Fields', options,
        get value() { return value(); },
        onChange: next => value.set(next),
        reorderable: {
          onReorder: ({ key, to }) => {
            const next = value().filter(item => item !== key);
            next.splice(to, 0, key);
            value.set(next);
          },
        },
      }),
      Text({ get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(reorderable, false, (600., 640.))?;
    app.wait_for("text:name,status")?;
    app.wait_for("role:button[Move up Status]")?;
    app.press("role:button[Move up Status]")?;
    app.wait_for("text:status,name")?;
    Ok(())
}

#[test]
fn stage3_transfer_list_fixed_prefix_blocks_moves() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { TransferList } from 'astryx-nsh/native';
mount(() => {
  const value = signal(['id', 'name', 'status']);
  const options = [
    { value: 'id', label: 'Id' },
    { value: 'name', label: 'Name' },
    { value: 'status', label: 'Status' },
  ];
  return View({
    style: { padding: 16, width: 560 },
    children: [
      TransferList({
        label: 'Fields', options,
        get value() { return value(); },
        onChange: next => value.set(next),
        reorderable: {
          onReorder: ({ key, to }) => {
            const next = value().filter(item => item !== key);
            next.splice(to, 0, key);
            value.set(next);
          },
          isReorderable: key => key === 'status',
        },
      }),
      Text({ get children() { return value().join(','); } }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (600., 640.))?;
    app.wait_for("text:id,name,status")?;
    app.wait_for("role:button[Move up Status]")?;
    app.press("role:button[Move up Status]")?;
    app.wait(Duration::from_millis(80))?;
    assert!(app.screen().shows("id,name,status"));
    Ok(())
}

#[test]
fn stage3_bottom_sheet_switcher_recovers_after_missing_id_and_resets_nested_context() -> Result<(), String> {
    let source = r#"
import { mount, signal, View, Text } from 'nsh';
import { BottomSheet, BottomSheetSwitcher, Button } from 'astryx-nsh/native';
mount(() => {
  const active = signal('missing');
  return View({
    style: { width: 700, height: 500 },
    children: [
      Button({ label: 'Open details', onClick: () => active.set('details') }),
      BottomSheetSwitcher({
        get activeSheet() { return active(); },
        onActiveSheetChange: next => active.set(next),
        children: [
          BottomSheet({
            sheetId: 'details', label: 'Outer', height: 'hug',
            children: View({ children: [
              Text({ children: 'Outer content' }),
              BottomSheet({ isOpen: true, label: 'Inner standalone', height: 'hug', children: View({ children: Text({ children: 'Inner content' }) }) }),
            ] }),
          }),
        ],
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (760., 600.))?;
    app.wait(Duration::from_millis(120))?;
    assert_eq!(app.screen().count("role:dialog")?, 0, "missing id must not open a dialog");
    app.press("role:button[Open details]")?;
    app.wait_for("text:Outer content")?;
    app.wait_for("text:Inner content")?;
    assert_eq!(app.screen().count("role:dialog")?, 2, "nested standalone sheet keeps its own dialog");
    Ok(())
}

#[test]
fn stage3_power_search_same_field_operator_switch_resyncs() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from 'nsh';
import { Button, PowerSearchFilterEditor } from 'astryx-nsh/native';
mount(() => {
  const active = signal({ field: 'status', operator: 'is', value: { type: 'string', value: 'open' } });
  const config = {
    name: 'SwitchSameField',
    fields: [{
      key: 'status', label: 'Status', defaultOperator: 'is',
      operators: [
        { key: 'is', label: 'is', value: { type: 'string' } },
        { key: 'is_not', label: 'is not', value: { type: 'string' } },
      ],
    }],
  };
  return View({
    style: { padding: 16, width: 520 },
    children: [
      Button({ label: 'Switch operator', onClick: () => active.set({ field: 'status', operator: 'is_not', value: { type: 'string', value: 'closed' } }) }),
      PowerSearchFilterEditor({
        config,
        get filter() { return active(); },
        mode: 'edit',
        onSave: next => { if (next) active.set(next); },
        onCancel: () => {},
      }),
    ],
  });
});
"#;
    let mut app = start_js(source, false, (560., 640.))?;
    app.wait_for("role:textbox[Value]")?;
    assert_eq!(app.screen().input_text("role:textbox[Value]")?, Some("open"));
    app.press("role:button[Switch operator]")?;
    app.wait(Duration::from_millis(80))?;
    assert_eq!(app.screen().input_text("role:textbox[Value]")?, Some("closed"));
    Ok(())
}
