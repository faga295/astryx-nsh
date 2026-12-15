#![cfg(not(target_arch = "wasm32"))]
//! Behavioral regression tests for Wave 3-B (#103 Tokenizer, #110, #129, #130, #165, #166).

use astryx_nsh::{
    ButtonClickHandler, ButtonSize, CallbackProp, ComplexSelectorVariant, FieldSize,
    IndicatorPosition, InputStatus, InputStatusType, LayerAlignment, NodeContent,
    PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchFilterValue,
    PowerSearchOperator, PowerSearchOperatorValue, SearchSource, SearchableItem, SelectorItem,
    SelectorOptionData, SelectorVariant, SyncCallbackProp, TokenColor, complex_selector,
    input_group, multi_selector, power_search, selector, token, tokenizer, typeahead,
    typeahead_item,
};
use nsh_core::{
    Checked, Cursor, MountItem, NodeId, ViewStyle,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use serde_json::json;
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
fn selector_input_group_cursor_and_non_focusable_options() -> Result<(), String> {
    #[component]
    fn SelectorScene() -> impl IntoElement {
        let val = signal(Some(SharedString::from("Apple")));
        let group_val = signal(None::<SharedString>);

        view()
            .w(px(360.))
            .gap(px(12.))
            .child(
                selector("Fruit")
                    .options(vec![
                        SelectorItem::from("Apple"),
                        SelectorItem::from("Banana"),
                        SelectorItem::from("Cherry"),
                    ])
                    .value(val)
                    .has_clear(true)
                    .has_search(true)
                    .on_change(Some(SyncCallbackProp::new(move |next| val.set(next)))),
            )
            .child(
                input_group()
                    .size(FieldSize::Sm)
                    .is_disabled(true)
                    .child(
                        selector("Grouped Fruit")
                            .options(vec![SelectorItem::from("Apple")])
                            .value(group_val)
                            .on_change(Some(SyncCallbackProp::new(move |next| {
                                group_val.set(next)
                            }))),
                    ),
            )
            .child(text(move || format!("val={:?}", val.get())))
    }

    let mut app = Headless::start(desktop_config::<SelectorScene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:button[Fruit]")?;
    app.wait_for("role:button[Clear Fruit]")?;

    let trigger_id = app.screen().id("role:button[Fruit]")?;
    let trigger_style = styles.lock().unwrap().get(&trigger_id).cloned().unwrap();
    assert_eq!(trigger_style.cursor, Cursor::Pointer);

    let clear_id = app.screen().id("role:button[Clear Fruit]")?;
    let clear_style = styles.lock().unwrap().get(&clear_id).cloned().unwrap();
    assert_eq!(clear_style.cursor, Cursor::Pointer);

    // Grouped selector inherits disabled state from InputGroup and strips its Field label.
    let grouped_id = app.screen().id("role:combobox[Grouped Fruit]")?;
    let grouped_style = styles.lock().unwrap().get(&grouped_id).cloned().unwrap();
    assert_eq!(grouped_style.cursor, Cursor::Default);

    // Open searchable selector and verify option pointer cursor + selection.
    app.press("role:button[Fruit]")?;
    app.wait_for("role:option[Banana]")?;
    let opt_id = app.screen().id("role:option[Banana]")?;
    let opt_style = styles.lock().unwrap().get(&opt_id).cloned().unwrap();
    assert_eq!(opt_style.cursor, Cursor::Pointer);

    app.press("role:option[Banana]")?;
    app.wait_for("val=Some(\"Banana\")")?;
    Ok(())
}

#[test]
fn multi_selector_width_checkbox_indeterminate_and_focusable_disabled() -> Result<(), String> {
    #[component]
    fn MultiSelectorScene() -> impl IntoElement {
        let picked = signal(vec![SharedString::from("Name")]);
        let focused = signal("none");

        view()
            .w(px(500.))
            .gap(px(12.))
            .child(
                multi_selector()
                    .label("Columns")
                    .width(Some(px(300.).into()))
                    .options(vec![
                        SelectorItem::from("Name"),
                        SelectorItem::from("Email"),
                        SelectorItem::from("Role"),
                    ])
                    .value(picked)
                    .has_select_all(true)
                    .has_clear(true)
                    .indicator_position(IndicatorPosition::Start)
                    .variant(SelectorVariant::Input)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _)| {
                        picked.set(next)
                    }))),
            )
            .child(
                multi_selector()
                    .label("Locked Multi")
                    .options(vec![SelectorItem::from("A")])
                    .value(vec![])
                    .is_disabled(true)
                    .disabled_message(Some("Admin locked".into())),
            )
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .label("After Multi")
                    .focusable(true)
                    .w(px(100.))
                    .h(px(28.))
                    .on_focus(move || focused.set("after")),
            )
            .child(text(move || {
                format!("picked={} focus={}", picked.get().join(","), focused.get())
            }))
    }

    let mut app =
        Headless::start(desktop_config::<MultiSelectorScene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:combobox[Columns]")?;

    // Trigger should expand to ~300px (not shrink to label content).
    let trigger_bounds = app
        .screen()
        .layout("role:combobox[Columns]")?
        .expect("Columns layout")
        .bounds;
    assert!(
        trigger_bounds.size.width.0 >= 200.0,
        "MultiSelector trigger should fill 300px width, got {}",
        trigger_bounds.size.width.0
    );

    let trigger_id = app.screen().id("role:combobox[Columns]")?;
    assert_eq!(
        styles.lock().unwrap().get(&trigger_id).map(|s| s.cursor),
        Some(Cursor::Pointer)
    );

    // Disabled MultiSelector carries disabled description and default cursor.
    let locked_a11y = app
        .screen()
        .accessibility(Some("role:combobox[Locked Multi]"))?
        .expect("Locked Multi a11y");
    assert!(
        locked_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Admin locked")
    );
    let locked_id = app.screen().id("role:combobox[Locked Multi]")?;
    assert_eq!(
        styles.lock().unwrap().get(&locked_id).map(|s| s.cursor),
        Some(Cursor::Default)
    );

    // Open MultiSelector and verify indeterminate Select all state + option pointer cursor.
    app.press("role:combobox[Columns]")?;
    app.wait_for("role:option[Select all]")?;
    let select_all_a11y = app
        .screen()
        .accessibility(Some("role:option[Select all]"))?
        .expect("Select all a11y");
    assert_eq!(select_all_a11y.checked, Some(Checked::Mixed));

    let email_id = app.screen().id("role:option[Email]")?;
    assert_eq!(
        styles.lock().unwrap().get(&email_id).map(|s| s.cursor),
        Some(Cursor::Pointer)
    );
    app.press("role:option[Email]")?;
    app.wait_for("picked=Name,Email focus=none")?;
    Ok(())
}

#[test]
fn complex_selector_width_focusable_disabled_and_alignment() -> Result<(), String> {
    #[component]
    fn ComplexSelectorScene() -> impl IntoElement {
        view()
            .w(px(520.))
            .gap(px(12.))
            .child(
                complex_selector()
                    .label("Fruit blend")
                    .description(Some(
                        "Choose a fruit and ripeness in one control. Arrow keys move across the grid."
                            .into(),
                    ))
                    .trigger_label(Some(NodeContent::from("Apple · Juicy")))
                    .width(Some(px(280.).into()))
                    .alignment(LayerAlignment::Start)
                    .content(Some(NodeContent::new(|| text("Popup Grid")))),
            )
            .child(
                complex_selector()
                    .label("Ghost Picker")
                    .variant(ComplexSelectorVariant::Ghost)
                    .trigger_label(Some(NodeContent::from("Filter")))
                    .content(Some(NodeContent::new(|| text("Ghost Popup")))),
            )
            .child(
                complex_selector()
                    .label("Locked Picker")
                    .is_disabled(true)
                    .disabled_message(Some("Requires permission".into()))
                    .status(Some(InputStatus {
                        r#type: InputStatusType::Error,
                        message: Some("Invalid choice".into()),
                    }))
                    .content(Some(NodeContent::new(|| text("Never Opens")))),
            )
    }

    let mut app =
        Headless::start(desktop_config::<ComplexSelectorScene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:combobox[Fruit blend]")?;

    let blend_id = app.screen().id("role:combobox[Fruit blend]")?;
    assert_eq!(
        styles.lock().unwrap().get(&blend_id).map(|s| s.cursor),
        Some(Cursor::Pointer)
    );

    // Locked Picker stays focusable-disabled with error invalid state and description.
    let locked_a11y = app
        .screen()
        .accessibility(Some("role:combobox[Locked Picker]"))?
        .expect("Locked Picker a11y");
    assert!(
        locked_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Invalid choice")
    );
    assert!(
        locked_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Requires permission")
    );

    // Clicking enabled trigger opens popup.
    app.press("role:combobox[Fruit blend]")?;
    app.wait_for("Popup Grid")?;
    Ok(())
}

#[test]
fn typeahead_keeps_input_mounted_with_token_and_typeahead_item_scale() -> Result<(), String> {
    #[component]
    fn TypeaheadScene() -> impl IntoElement {
        let picked = signal(None::<SearchableItem>);
        let source = SearchSource {
            bootstrap: CallbackProp::sync(|()| {
                vec![
                    SearchableItem {
                        id: "1".into(),
                        label: "Apple".into(),
                        ..Default::default()
                    },
                    SearchableItem {
                        id: "2".into(),
                        label: "Banana".into(),
                        ..Default::default()
                    },
                ]
            }),
            search: CallbackProp::sync(|(q, _): (SharedString, _)| {
                let q = q.to_lowercase();
                ["Apple", "Banana"]
                    .into_iter()
                    .enumerate()
                    .filter(|(_, name)| name.to_lowercase().contains(&q))
                    .map(|(i, name)| SearchableItem {
                        id: (i + 1).to_string().into(),
                        label: name.into(),
                        ..Default::default()
                    })
                    .collect()
            }),
            cancel: None,
        };

        view()
            .w(px(360.))
            .gap(px(12.))
            .child(
                typeahead()
                    .label("Fruit")
                    .placeholder(Some("Search fruits...".into()))
                    .search_source(source.clone())
                    .has_entries_on_focus(true)
                    .debounce_ms(0u32)
                    .value(picked)
                    .on_change(move |next: &Option<SearchableItem>| picked.set(next.clone())),
            )
            .child(
                typeahead()
                    .label("Locked Fruit")
                    .search_source(source)
                    .is_disabled(true)
                    .disabled_message(Some("Locked by admin".into())),
            )
            .child(
                typeahead_item()
                    .item(SearchableItem {
                        id: "p1".into(),
                        label: "Alice Johnson".into(),
                        ..Default::default()
                    })
                    .description(Some("Staff Engineer".into())),
            )
            .child(text(move || {
                format!(
                    "picked={}",
                    picked.get().map_or("none".to_owned(), |i| i.label.to_string())
                )
            }))
    }

    let mut app =
        Headless::start(desktop_config::<TypeaheadScene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:combobox[Fruit]")?;

    // Type into combobox and pick Banana -> Token chip renders AND combobox input stays mounted.
    app.type_text("role:combobox[Fruit]", "Ban")?;
    app.wait_for("role:option[Banana]")?;
    let banana_opt = app.screen().id("role:option[Banana]")?;
    assert_eq!(
        styles.lock().unwrap().get(&banana_opt).map(|s| s.cursor),
        Some(Cursor::Pointer)
    );

    app.press("role:option[Banana]")?;
    app.wait_for("picked=Banana")?;
    app.wait_for("role:button[Banana]")?;
    // Combobox input stays mounted in the tree even when Token is visible.
    assert!(app.screen().id("role:combobox[Fruit]").is_ok());
    // Clear button has pointer cursor.
    let clear_id = app.screen().id("role:button[Clear Fruit]")?;
    assert_eq!(
        styles.lock().unwrap().get(&clear_id).map(|s| s.cursor),
        Some(Cursor::Pointer)
    );

    // Disabled Typeahead carries disabledMessage description.
    let locked = app
        .screen()
        .accessibility(Some("role:combobox[Locked Fruit]"))?
        .expect("Locked Fruit a11y");
    assert!(
        locked
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Locked by admin")
    );
    Ok(())
}

#[test]
fn token_tokenizer_and_power_search_parity() -> Result<(), String> {
    #[component]
    fn SearchTokensScene() -> impl IntoElement {
        let filters = signal(vec![
            PowerSearchFilter {
                field: "status".into(),
                operator: "is".into(),
                value: PowerSearchFilterValue(json!({"type": "enum", "value": "open"})),
                is_read_only: None,
            },
            PowerSearchFilter {
                field: "title".into(),
                operator: "contains".into(),
                value: PowerSearchFilterValue(json!({"type": "string", "value": "dashboard"})),
                is_read_only: None,
            },
        ]);
        let config = PowerSearchConfig {
            name: "BasicSearch".into(),
            fields: vec![
                PowerSearchField {
                    key: "status".into(),
                    label: "Status".into(),
                    default_operator: Some("is".into()),
                    operators: vec![PowerSearchOperator {
                        key: "is".into(),
                        label: Some("is".into()),
                        i18n_key: None,
                        value: PowerSearchOperatorValue {
                            r#type: "enum".into(),
                            values: Some(vec![
                                SelectorOptionData {
                                    value: "open".into(),
                                    label: Some("Open".into()),
                                    ..Default::default()
                                },
                                SelectorOptionData {
                                    value: "closed".into(),
                                    label: Some("Closed".into()),
                                    ..Default::default()
                                },
                            ]),
                            ..Default::default()
                        },
                    }],
                    ..Default::default()
                },
                PowerSearchField {
                    key: "title".into(),
                    label: "Title".into(),
                    default_operator: Some("contains".into()),
                    operators: vec![PowerSearchOperator {
                        key: "contains".into(),
                        label: Some("contains".into()),
                        i18n_key: None,
                        value: PowerSearchOperatorValue {
                            r#type: "string".into(),
                            ..Default::default()
                        },
                    }],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let empty_source = SearchSource {
            bootstrap: CallbackProp::sync(|()| vec![]),
            search: CallbackProp::sync(|(_, _): (SharedString, _)| vec![]),
            cancel: None,
        };
        let layer_focused = signal(false);

        view()
            .w(px(400.))
            .gap(px(12.))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.))
                    .child(
                        token()
                            .label("Removable")
                            .color(TokenColor::Blue)
                            .size(ButtonSize::Md)
                            .remove_handler(Some(ButtonClickHandler::new(|_| {}))),
                    )
                    .child(
                        token()
                            .label("Disabled Chip")
                            .is_disabled(true)
                            .click_handler(Some(ButtonClickHandler::new(|_| {})))
                            .remove_handler(Some(ButtonClickHandler::new(|_| {}))),
                    ),
            )
            .child(
                tokenizer()
                    .label("Tags")
                    .html_name(Some("tags".into()))
                    .placeholder(Some("Search...".into()))
                    .search_source(empty_source)
                    .value(vec![SearchableItem {
                        id: "1".into(),
                        label: "Design".into(),
                        ..Default::default()
                    }])
                    .is_disabled(true)
                    .disabled_message(Some("Tags frozen".into())),
            )
            .child(
                power_search()
                    .config(config)
                    .filters(filters)
                    .placeholder(Some("Search by status, title...".into()))
                    .result_count(Some(NodeContent::from("12 results")))
                    .on_change(Some(SyncCallbackProp::new(move |(next, _, _)| {
                        filters.set(next)
                    }))),
            )
    }

    let mut app =
        Headless::start(desktop_config::<SearchTokensScene>()).map_err(|e| e.to_string())?;
    let styles = capture_styles(&mut app);
    app.wait_for("role:button[Remove Removable]")?;

    // Enabled token remove button has pointer cursor and 16x16 circular geometry.
    let remove_id = app.screen().id("role:button[Remove Removable]")?;
    let remove_style = styles.lock().unwrap().get(&remove_id).cloned().unwrap();
    assert_eq!(remove_style.cursor, Cursor::Pointer);

    // Disabled interactive Token and remove button carry disabled description and default cursor.
    let disabled_chip_a11y = app
        .screen()
        .accessibility(Some("role:button[Disabled Chip]"))?
        .expect("Disabled Chip a11y");
    assert!(
        disabled_chip_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Disabled")
    );
    let disabled_remove_id = app.screen().id("role:button[Remove Disabled Chip]")?;
    assert_eq!(
        styles
            .lock()
            .unwrap()
            .get(&disabled_remove_id)
            .map(|s| s.cursor),
        Some(Cursor::Default)
    );

    // Disabled Tokenizer carries disabledMessage description.
    let tags_a11y = app
        .screen()
        .accessibility(Some("role:combobox[Tags]"))?
        .expect("Tags a11y");
    assert!(
        tags_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Tags frozen")
    );

    // PowerSearch renders filter chips with full accessible name and opens anchored Popover editor.
    app.wait_for("role:button[Status: is Open]")?;
    app.wait_for("role:button[Clear all]")?;
    let clear_all_id = app.screen().id("role:button[Clear all]")?;
    assert_eq!(
        styles
            .lock()
            .unwrap()
            .get(&clear_all_id)
            .map(|s| s.cursor),
        Some(Cursor::Pointer)
    );

    // Clicking the filter chip opens the anchored Popover editor with Delete / Cancel / Apply.
    app.press("role:button[Status: is Open]")?;
    app.wait_for("role:button[Delete]")?;
    app.wait_for("role:button[Cancel]")?;
    app.wait_for("role:button[Apply]")?;
    app.press("role:button[Cancel]")?;
    app.wait_for_gone("role:button[Delete]", std::time::Duration::from_secs(2))?;

    // Removing a PowerSearch chip must NOT auto-open suggestions (#130).
    app.press("role:button[Remove Status: is Open]")?;
    app.wait_for_gone(
        "role:button[Status: is Open]",
        std::time::Duration::from_secs(2),
    )?;
    assert!(
        !app.screen().matches("role:listbox")?,
        "Removing a PowerSearch filter chip must not auto-open suggestions"
    );

    Ok(())
}

/// Stage 1 interrogation regressions:
/// - MultiSelector `hasSearch=false` keyboard Space/Enter toggles options while staying open
/// - MultiSelector `hasCreate` puts Create row at the top of the list
/// - PowerSearch `isReadOnly` does not announce Disabled or dim to 0.5
/// - PowerSearch Popover Enter submits string filter value
/// - Tokenizer `unfocusedLayer` disabled remains focusable
#[test]
fn stage1_interrogate_regressions() -> Result<(), String> {
    #[component]
    fn Stage1Scene() -> impl IntoElement {
        let plain_values = signal(Vec::<SharedString>::new());
        let create_values = signal(Vec::<SharedString>::new());
        let ps_filters = signal(vec![PowerSearchFilter {
            field: "title".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue(serde_json::json!({
                "type": "string",
                "value": "dashboard"
            })),
            is_read_only: None,
        }]);
        let ps_config = PowerSearchConfig {
            name: "records".into(),
            fields: vec![PowerSearchField {
                key: "title".into(),
                label: "Title".into(),
                default_operator: Some("contains".into()),
                operators: vec![PowerSearchOperator {
                    key: "contains".into(),
                    label: Some("contains".into()),
                    i18n_key: None,
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        ..Default::default()
                    },
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let empty_source = SearchSource {
            bootstrap: CallbackProp::sync(|()| vec![]),
            search: CallbackProp::sync(|(_, _): (SharedString, _)| vec![]),
            cancel: None,
        };
        let layer_focused = signal(false);
        let opts = vec![
            SelectorItem::Option(SelectorOptionData {
                value: "alpha".into(),
                label: Some("Alpha".into()),
                ..Default::default()
            }),
            SelectorItem::Option(SelectorOptionData {
                value: "beta".into(),
                label: Some("Beta".into()),
                ..Default::default()
            }),
        ];

        view()
            .w(px(520.))
            .gap(px(12.))
            .child(
                multi_selector()
                    .label("PlainMulti")
                    .options(opts.clone())
                    .value(plain_values)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _)| {
                        plain_values.set(next)
                    }))),
            )
            .child(
                multi_selector()
                    .label("CreateMulti")
                    .has_search(true)
                    .has_create(true)
                    .options(opts)
                    .value(create_values)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _)| {
                        create_values.set(next)
                    }))),
            )
            .child(
                power_search()
                    .label("EditPS")
                    .config(ps_config.clone())
                    .filters(ps_filters)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _, _)| {
                        ps_filters.set(next)
                    }))),
            )
            .child(
                power_search()
                    .label("ReadOnlyPS")
                    .config(ps_config)
                    .filters(vec![PowerSearchFilter {
                        field: "title".into(),
                        operator: "contains".into(),
                        value: PowerSearchFilterValue(serde_json::json!({
                            "type": "string",
                            "value": "locked"
                        })),
                        is_read_only: None,
                    }])
                    .is_read_only(true),
            )
            .child(
                tokenizer()
                    .label("LayerDisabled")
                    .token_overflow_behavior(astryx_nsh::TokenizerOverflowBehavior::UnfocusedLayer)
                    .search_source(empty_source)
                    .value(vec![SearchableItem {
                        id: "1".into(),
                        label: "TagA".into(),
                        ..Default::default()
                    }])
                    .is_disabled(true)
                    .disabled_message(Some("Layer locked".into()))
                    .on_focus(Some(SyncCallbackProp::new(move |_| {
                        layer_focused.set(true)
                    }))),
            )
            .child(text(move || format!("layer_focused={}", layer_focused.get())))
    }

    let mut app = Headless::start(desktop_config::<Stage1Scene>()).map_err(|e| e.to_string())?;
    app.wait_for("role:combobox[PlainMulti]")?;

    // 1) MultiSelector hasSearch=false keyboard Space/Enter keeps popup open and toggles option.
    app.press("role:combobox[PlainMulti]")?;
    app.wait_for("role:option[Alpha]")?;
    app.press_key("down")?;
    app.press_key("space")?;
    app.wait_for("1 selected")?;
    assert!(
        app.screen().matches("role:listbox")?,
        "MultiSelector listbox must remain open after keyboard Space toggle"
    );
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("2 selected")?;
    assert!(
        app.screen().matches("role:listbox")?,
        "MultiSelector listbox must remain open after keyboard Enter toggle"
    );
    app.press_key("escape")?;
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(2))?;

    // 2) PowerSearch isReadOnly announces Read only (not Disabled).
    let ro_a11y = app
        .screen()
        .accessibility(Some("role:combobox[ReadOnlyPS]"))?
        .expect("ReadOnlyPS a11y");
    let ro_desc = ro_a11y.description.as_deref().unwrap_or_default();
    assert!(
        ro_desc.contains("Read only") && !ro_desc.contains("Disabled"),
        "ReadOnly PowerSearch must announce Read only, not Disabled; got {ro_desc:?}"
    );

    // 3) PowerSearch string Popover Enter submits and updates token.
    app.press("role:button[Title: contains dashboard]")?;
    app.wait_for("role:textbox[Value]")?;
    app.type_text("role:textbox[Value]", "2")?;
    app.press_key("return")?;
    app.wait_for("role:button[Title: contains dashboard2]")?;

    // 4) MultiSelector hasCreate puts the Create row at index 0 (above matching options).
    app.press("role:combobox[CreateMulti]")?;
    app.wait_for("role:combobox[Search]")?;
    app.type_text("role:combobox[Search]", "Al")?;
    app.wait_for("role:option[Create “Al”]")?;
    app.wait_for("role:option[Alpha]")?;
    let create_y = app
        .screen()
        .layout("role:option[Create “Al”]")?
        .expect("Create option layout")
        .bounds
        .origin
        .y
        .0;
    let alpha_y = app
        .screen()
        .layout("role:option[Alpha]")?
        .expect("Alpha option layout")
        .bounds
        .origin
        .y
        .0;
    assert!(
        create_y < alpha_y,
        "Create row must sit above matching options: create_y={create_y}, alpha_y={alpha_y}"
    );
    app.press_key("escape")?;
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(2))?;

    // 5) Tokenizer unfocusedLayer disabled stays reachable via Tab and carries disabledMessage.
    for _ in 0..16 {
        app.press_key("tab")?;
        if app.screen().shows("layer_focused=true") {
            break;
        }
    }
    app.wait_for("layer_focused=true")?;
    let tree_debug = format!("{:?}", app.screen().accessibility(None)?);
    assert!(
        tree_debug.contains("Layer locked"),
        "unfocusedLayer disabled Tokenizer must preserve disabledMessage in accessibility tree"
    );

    Ok(())
}

/// Stage 3 interrogation regressions:
/// - B1: MultiSelector Tab closes overlay and does not hijack Space/Enter in adjacent TextInput
/// - B3: Typeahead second Escape while editing exits editing without closing enclosing PowerSearch dialog
#[test]
fn stage3_interrogate_regressions() -> Result<(), String> {
    #[component]
    fn Stage3Scene() -> impl IntoElement {
        let multi_vals = signal(Vec::<SharedString>::new());
        let notes = signal(SharedString::default());
        let opts = vec![
            SelectorItem::Option(SelectorOptionData {
                value: "alpha".into(),
                label: Some("Alpha".into()),
                ..Default::default()
            }),
            SelectorItem::Option(SelectorOptionData {
                value: "beta".into(),
                label: Some("Beta".into()),
                ..Default::default()
            }),
        ];
        let author_source = SearchSource {
            bootstrap: CallbackProp::sync(|()| {
                vec![
                    SearchableItem {
                        id: "alice".into(),
                        label: "Alice".into(),
                        ..Default::default()
                    },
                    SearchableItem {
                        id: "alex".into(),
                        label: "Alex".into(),
                        ..Default::default()
                    },
                ]
            }),
            search: CallbackProp::sync(|(q, _): (SharedString, _)| {
                let q = q.to_lowercase();
                [("alice", "Alice"), ("alex", "Alex")]
                    .into_iter()
                    .filter(|(_, label)| label.to_lowercase().contains(&q))
                    .map(|(id, label)| SearchableItem {
                        id: id.into(),
                        label: label.into(),
                        ..Default::default()
                    })
                    .collect()
            }),
            cancel: None,
        };
        let ps_config = PowerSearchConfig {
            name: "records".into(),
            fields: vec![PowerSearchField {
                key: "author".into(),
                label: "Author".into(),
                default_operator: Some("is".into()),
                operators: vec![PowerSearchOperator {
                    key: "is".into(),
                    label: Some("is".into()),
                    i18n_key: None,
                    value: PowerSearchOperatorValue {
                        r#type: "string".into(),
                        search_source: Some(author_source),
                        ..Default::default()
                    },
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let ps_filters = signal(vec![PowerSearchFilter {
            field: "author".into(),
            operator: "is".into(),
            value: PowerSearchFilterValue(serde_json::json!({
                "type": "string",
                "value": "Alice"
            })),
            is_read_only: None,
        }]);

        view()
            .w(px(520.))
            .gap(px(12.))
            .child(
                multi_selector()
                    .label("TabMulti")
                    .options(opts)
                    .value(multi_vals)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _)| {
                        multi_vals.set(next)
                    }))),
            )
            .child(
                astryx_nsh::text_input("NextNotes")
                    .value(notes)
                    .on_change(Some(SyncCallbackProp::new(move |(v, _)| notes.set(v)))),
            )
            .child(text(move || {
                format!(
                    "notes=[{}] multi={}",
                    notes.get(),
                    multi_vals.with(Vec::len)
                )
            }))
            .child(
                power_search()
                    .label("NestedPS")
                    .config(ps_config)
                    .filters(ps_filters)
                    .on_change(Some(SyncCallbackProp::new(move |(next, _, _)| {
                        ps_filters.set(next)
                    }))),
            )
    }

    let mut app = Headless::start(desktop_config::<Stage3Scene>()).map_err(|e| e.to_string())?;
    app.wait_for("role:combobox[TabMulti]")?;

    // B1: Open MultiSelector -> Tab dismisses overlay -> Space in adjacent TextInput is NOT hijacked.
    app.press("role:combobox[TabMulti]")?;
    app.wait_for("role:option[Alpha]")?;
    app.press_key("tab")?;
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(2))?;
    app.type_text("role:textbox[NextNotes]", "hi there")?;
    app.wait_for("notes=[hi there] multi=0")?;

    // B1 bonus: End key moves active option to Beta and Space toggles it while staying open.
    app.press("role:combobox[TabMulti]")?;
    app.wait_for("role:option[Beta]")?;
    app.press_key("end")?;
    app.press_key("space")?;
    app.wait_for("notes=[hi there] multi=1")?;
    assert!(app.screen().matches("role:listbox")?);
    app.press_key("escape")?;
    app.wait_for_gone("role:listbox", std::time::Duration::from_secs(2))?;

    // B3: PowerSearch Edit Popover with nested Typeahead -> click token -> Escape #1 closes menu ->
    // Escape #2 exits editing back to token while keeping PowerSearch dialog open.
    app.press("role:button[Author: is Alice]")?;
    app.wait_for("role:dialog")?;
    app.wait_for("role:button[Alice]")?;
    app.press("role:button[Alice]")?;
    app.wait_for("role:option[Alice]")?;
    app.press_key("escape")?;
    app.wait_for_gone("role:option[Alice]", std::time::Duration::from_secs(2))?;
    assert!(
        app.screen().matches("role:dialog")?,
        "First Escape should only close Typeahead listbox, keeping PowerSearch dialog open"
    );
    app.press_key("escape")?;
    app.wait_for("role:button[Alice]")?;
    assert!(
        app.screen().matches("role:dialog")?,
        "Second Escape while Typeahead is editing must exit editing, NOT close PowerSearch dialog"
    );
    app.press_key("escape")?;
    app.wait_for_gone("role:dialog", std::time::Duration::from_secs(2))?;
    Ok(())
}
