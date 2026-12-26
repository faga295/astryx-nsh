#![cfg(not(target_arch = "wasm32"))]

use astryx_nsh::{
    ButtonClickHandler, DialogPurpose, DropdownMenuButtonProps, DropdownMenuOption,
    DropdownMenuTriggerProps, NodeContent, PopoverPresentation, button, dialog, dropdown_menu,
    dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_radio_group,
    dropdown_menu_radio_item, popover,
};
use nsh_core::{
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

#[component]
fn PopoverApiScene() -> impl IntoElement {
    let open = signal(false);
    let legacy_open = signal(true);
    view()
        .child(
            popover()
                .is_open(move || Some(open.get()))
                .open(move || Some(legacy_open.get()))
                .label("Canonical panel")
                .trigger(astryx_nsh::NodeContent::element(button("Legacy trigger")))
                .on_open_change(move |next: &bool| open.set(*next))
                .content(astryx_nsh::NodeContent::element(
                    button("Finish").on_click(move || open.set(false)),
                ))
                .child(button("Canonical trigger")),
        )
        .child(text(move || {
            if open.get() {
                "state:open"
            } else {
                "state:closed"
            }
        }))
}

#[test]
fn popover_children_button_drives_scalar_controlled_state_and_canonical_precedence()
-> Result<(), String> {
    let mut app = start::<PopoverApiScene>()?;
    app.wait_for("Canonical trigger")?;
    assert!(
        !app.screen().shows("Legacy trigger"),
        "canonical children/content override legacy trigger"
    );
    assert!(
        !app.screen().shows("Finish"),
        "isOpen overrides the open compatibility alias"
    );
    app.press("Canonical trigger")?;
    app.wait_for("text:state:open")?;
    app.wait_for("Finish")?;
    app.press("Finish")?;
    app.wait_for("text:state:closed")?;
    app.wait_for_gone("Finish", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Finish")?;
    app.press_key("escape")?;
    app.wait_for("text:state:closed")
}

#[component]
fn MenuApiScene() -> impl IntoElement {
    let checked = signal(false);
    let choice = signal(Some(SharedString::from("one")));
    view()
        .child(
            dropdown_menu()
                .button(DropdownMenuButtonProps {
                    label: "Options".into(),
                    ..Default::default()
                })
                .child(
                    dropdown_menu_checkbox_item()
                        .label(NodeContent::from("Keep open"))
                        .value(checked)
                        .on_change(move |next: &bool| checked.set(*next)),
                )
                .child(
                    dropdown_menu_radio_group()
                        .label("Choice")
                        .value(choice)
                        .on_change(move |value: &SharedString| choice.set(Some(value.clone())))
                        .child(
                            dropdown_menu_radio_item()
                                .value("one")
                                .label(NodeContent::from("First")),
                        )
                        .child(
                            dropdown_menu_radio_item()
                                .value("two")
                                .label(NodeContent::from("Second")),
                        ),
                ),
        )
        .child(text(move || format!("checked:{}", checked.get())))
        .child(text(move || {
            format!("choice:{}", choice.get().unwrap_or_default())
        }))
}

#[test]
fn menu_checkbox_default_stays_open_and_radio_choice_closes() -> Result<(), String> {
    let mut app = start::<MenuApiScene>()?;
    app.wait_for("Options")?;
    app.press("Options")?;
    app.wait_for("Keep open")?;
    app.press("Keep open")?;
    app.wait_for("text:checked:true")?;
    assert!(
        app.screen().shows("Second"),
        "checkbox selection keeps the menu open by default"
    );
    app.press("Second")?;
    app.wait_for("text:choice:two")?;
    app.wait_for_gone("Keep open", Duration::from_secs(2))?;

    app.press("Options")?;
    app.wait_for("Keep open")?;
    app.press_key("home")?;
    app.press_key("return")?;
    app.wait_for("text:checked:false")?;
    app.press_key("down")?;
    app.press_key("return")?;
    app.wait_for("text:choice:one")?;
    app.wait_for_gone("Keep open", Duration::from_secs(2))
}

#[component]
fn DialogApiScene() -> impl IntoElement {
    let open = signal(false);
    let required = signal(false);
    view()
        .child(button("Open form").on_click(move || {
            required.set(false);
            open.set(true);
        }))
        .child(button("Open required").on_click(move || {
            required.set(true);
            open.set(true);
        }))
        .child(
            dialog("Controlled dialog")
                .is_open(move || Some(open.get()))
                .purpose(move || {
                    if required.get() {
                        DialogPurpose::Required
                    } else {
                        DialogPurpose::Form
                    }
                })
                .on_open_change(move |next: &bool| open.set(*next))
                .child(button("Explicit close").on_click(move || open.set(false))),
        )
}

#[test]
fn dialog_form_accepts_escape_and_required_keeps_explicit_close() -> Result<(), String> {
    let mut app = start::<DialogApiScene>()?;
    app.wait_for("Open form")?;
    app.press("Open form")?;
    app.wait_for("Explicit close")?;
    app.press_key("escape")?;
    app.wait_for_gone("Explicit close", Duration::from_secs(2))?;
    app.press("Open required")?;
    app.wait_for("Explicit close")?;
    app.press_key("escape")?;
    assert!(app.screen().shows("Explicit close"));
    app.press("Explicit close")?;
    app.wait_for_gone("Explicit close", Duration::from_secs(2))
}

fn start<C: Component>() -> Result<Headless, String>
where
    C::Props: Default,
{
    let mut config = EngineConfig::new(windowed_root::<C>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    Headless::start(config).map_err(|error| format!("start overlay: {error}"))
}

#[component]
fn CustomMenuScene() -> impl IntoElement {
    dropdown_menu()
        .render_trigger(|props: &DropdownMenuTriggerProps| {
            let on_click = props.on_click.clone();
            let control = element_ref();
            props.trigger_ref.attach(control);
            button("Custom trigger")
                .element_ref(&control)
                .on_click(move || on_click.call())
        })
        .child(dropdown_menu_item().label(NodeContent::from("Custom action")))
}

#[test]
fn menu_custom_renderer_receives_native_trigger_interaction() -> Result<(), String> {
    let mut app = start::<CustomMenuScene>()?;
    app.wait_for("Custom trigger")?;
    app.press("Custom trigger")?;
    app.wait_for("Custom action")?;
    app.press_key("escape")?;
    app.wait_for_gone("Custom action", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Custom action")?;
    app.press_key("escape")?;
    app.wait_for_gone("Custom action", Duration::from_secs(2))
}

#[component]
fn DataMenuScene() -> impl IntoElement {
    let chosen = signal(false);
    view()
        .child(
            dropdown_menu()
                .button(DropdownMenuButtonProps {
                    label: "Data menu".into(),
                    icon: Some(NodeContent::new(|| text("★"))),
                    ..Default::default()
                })
                .items(vec![DropdownMenuOption {
                    id: Some("rich".into()),
                    label: NodeContent::new(|| view().child(text("Rich action"))),
                    description: Some(NodeContent::new(|| text("Rich description"))),
                    icon: Some(NodeContent::new(|| text("↓"))),
                    end_content: Some(NodeContent::new(|| text("Shortcut"))),
                    on_click: Some(ButtonClickHandler::new(move |_| chosen.set(true))),
                    ..Default::default()
                }]),
        )
        .child(text(move || {
            if chosen.get() {
                "Action complete"
            } else {
                "Action pending"
            }
        }))
}

#[test]
fn data_menu_renders_nested_content_and_invokes_callback() -> Result<(), String> {
    let mut app = start::<DataMenuScene>()?;
    app.wait_for("Data menu")?;
    app.press("Data menu")?;
    app.wait_for("Rich description")?;
    assert!(app.screen().shows("Shortcut"));
    app.press("Rich action")?;
    app.wait_for("Action complete")?;
    app.wait_for_gone("Rich description", Duration::from_secs(2))
}

#[component]
fn SheetPopoverScene() -> impl IntoElement {
    let open = signal(false);
    popover()
        .presentation(PopoverPresentation::BottomSheet)
        .label("Sheet panel")
        .is_open(move || Some(open.get()))
        .on_open_change(move |next: &bool| open.set(*next))
        .has_light_dismiss(false)
        .has_escape_dismiss(false)
        .content(astryx_nsh::NodeContent::element(
            button("Close sheet").on_click(move || open.set(false)),
        ))
        .child(button("Open sheet"))
}

#[test]
fn bottom_sheet_presentation_uses_controlled_visibility_and_escape_option() -> Result<(), String> {
    let mut app = start::<SheetPopoverScene>()?;
    app.wait_for("Open sheet")?;
    app.press("Open sheet")?;
    app.wait_for("role:dialog[Sheet panel]")?;
    app.wait_for("Close sheet")?;
    app.press_key("escape")?;
    assert!(app.screen().shows("Close sheet"));
    app.press("Close sheet")?;
    app.wait_for_gone("Close sheet", Duration::from_secs(2))
}

#[component]
fn ModalPopoverScene() -> impl IntoElement {
    let inside = signal(0);
    let background = signal(0);
    view()
        .p(px(40.))
        .gap(px(160.))
        .child(
            popover()
                .label("Modal anchored panel")
                .width(DefiniteLength::from(px(220.)))
                .has_close_button(false)
                .has_light_dismiss(false)
                .content(astryx_nsh::NodeContent::element(
                    view()
                        .child(
                            button("First inside")
                                .on_click(move || inside.update(|count| *count += 1)),
                        )
                        .child(
                            button("Second inside")
                                .on_click(move || inside.update(|count| *count += 1)),
                        )
                        .child(text(move || format!("Inside activations:{}", inside.get())))
                        .child(text(move || {
                            format!("Background activations:{}", background.get())
                        })),
                ))
                .child(button("Open modal popover")),
        )
        .child(button("Background action").on_click(move || background.update(|count| *count += 1)))
        .child(text(move || {
            format!("Background activations:{}", background.get())
        }))
}

#[test]
fn modal_popover_stays_anchored_and_keeps_keyboard_and_pointer_inside() -> Result<(), String> {
    let mut app = start::<ModalPopoverScene>()?;
    app.wait_for("Open modal popover")?;
    let trigger = app
        .screen()
        .layout("role:button[Open modal popover]")?
        .unwrap()
        .bounds;
    let background = app
        .screen()
        .layout("role:button[Background action]")?
        .unwrap()
        .bounds;
    app.press("Open modal popover")?;
    app.wait_for("First inside")?;
    let panel = app
        .screen()
        .layout("role:dialog[Modal anchored panel]")?
        .unwrap()
        .bounds;
    assert_eq!(panel.origin.x, trigger.origin.x);
    assert_eq!(
        panel.origin.y,
        trigger.origin.y + trigger.size.height + px(6.)
    );
    assert!(
        background.origin.y >= panel.origin.y + panel.size.height,
        "the background target must be outside the anchored panel"
    );

    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Inside activations:1")?;
    for _ in 0..8 {
        app.press_key("tab")?;
        app.press_key("return")?;
    }
    assert!(
        app.screen().shows("First inside"),
        "Tab must stay inside the open modal"
    );
    assert!(
        app.screen().shows("Background activations:0"),
        "{:?}",
        app.screen().texts()
    );
    // A real pointer lands on the modal backdrop over the named background.
    // Some test platforms report it as covered; others route the press there.
    assert!(
        app.press("Background action").is_err(),
        "modal backdrop covers background control"
    );
    assert!(app.screen().shows("First inside"));
    assert!(
        app.screen().shows("Background activations:0"),
        "{:?}",
        app.screen().texts()
    );

    app.press_key("escape")?;
    app.wait_for_gone("First inside", Duration::from_secs(2))?;
    app.press("Background action")?;
    app.wait_for("Background activations:1")
}

#[test]
fn menu_js_custom_trigger_forwards_cancellation_and_keyboard_detail() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {Button, DropdownMenu} from 'astryx-nsh/native';
mount(() => {
  const calls = signal(0), keyboard = signal(false), chosen = signal(false);
  const ids = new Map();
  const idsValid = signal(false);
  function recordId(name, props) {
    const {id} = {...props};
    if (!id || typeof id !== 'string' || id === props['aria-controls']) throw new Error('invalid trigger id');
    if (ids.has(name) && ids.get(name) !== id) throw new Error('trigger id changed');
    ids.set(name, id);
    idsValid.set(ids.size === 2 && ids.get('first') !== ids.get('second'));
  }
  return View({children: [
    DropdownMenu({
      renderTrigger: props => {
        recordId('first', props);
        return Button({
          ...props,
          label: 'Forwarded trigger',
          onClick: event => {
            calls.set(calls() + 1);
            keyboard.set(event.detail === 0);
            if (calls() === 1) event.preventDefault();
            props.onClick(event);
          }
        });
      },
      items: [{label: 'Forwarded action', onClick: () => chosen.set(true)}]
    }),
    DropdownMenu({items: [], renderTrigger: props => {
      recordId('second', props);
      return Button({label: 'Second trigger'});
    }}),
    Text({get children() { return 'Stable trigger id ' + idsValid(); }}),
    Text({get children() { return `Trigger calls ${calls()}`; }}),
    Text({get children() { return `Trigger keyboard ${keyboard()}`; }}),
    Text({get children() { return `Forwarded chosen ${chosen()}`; }})
  ]});
});
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Forwarded trigger")?;
    app.wait_for("Stable trigger id true")?;
    app.press("Forwarded trigger")?;
    app.wait_for("Trigger calls 1")?;
    assert!(!app.screen().shows("Forwarded action"));
    app.press("Forwarded trigger")?;
    app.wait_for("Forwarded action")?;
    app.press_key("escape")?;
    app.wait_for_gone("Forwarded action", Duration::from_secs(2))?;
    app.press_key("return")?;
    app.wait_for("Trigger keyboard true")?;
    app.wait_for("Stable trigger id true")?;
    app.wait_for("Forwarded action")?;
    app.press_key("return")?;
    app.wait_for("Forwarded chosen true")?;
    app.wait_for_gone("Forwarded action", Duration::from_secs(2))
}

#[test]
fn data_menu_ids_keep_focused_row_when_items_reorder() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu} from 'astryx-nsh/native';
mount(() => {
  const flipped = signal(false), alpha = signal(0), beta = signal(0);
  const first = {id: 'alpha', label: 'Alpha action', hasCloseOnSelect: false,
    onClick: () => { alpha.set(alpha() + 1); flipped.set(!flipped()); }};
  const second = {id: 'beta', label: 'Beta action', hasCloseOnSelect: false,
    onClick: () => beta.set(beta() + 1)};
  return View({children: [
    DropdownMenu({button: {label: 'Reorder menu'},
      get items() { return flipped() ? [second, first] : [first, second]; }}),
    Text({get children() { return `Reorder Alpha ${alpha()} Beta ${beta()}`; }})
  ]});
});
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Reorder menu")?;
    app.press_key("tab")?;
    app.press_key("return")?;
    app.wait_for("Alpha action")?;
    app.press_key("return")?;
    app.wait_for("Reorder Alpha 1 Beta 0")?;
    app.press_key("return")?;
    app.wait_for("Reorder Alpha 2 Beta 0")?;
    app.press_key("escape")?;
    app.wait_for_gone("Alpha action", Duration::from_secs(2))
}

#[test]
fn menu_icon_fields_resolve_semantic_names_and_preserve_custom_nodes() -> Result<(), String> {
    let source = r#"
import {mount, View, Text} from 'nsh';
import {DropdownMenu, DropdownMenuItem} from 'astryx-nsh/native';
mount(() => View({children: [
  DropdownMenu({button: {label: 'Data icons'}, items: [
    {id: 'known', label: 'Known data', icon: 'search'},
    {id: 'unknown', label: 'Unknown data', icon: 'unregistered-data-icon'},
    {id: 'custom', label: 'Custom data', icon: Text({children: 'Data glyph'})}
  ]}),
  DropdownMenu({button: {label: 'Compound icons'}, children: [
    DropdownMenuItem({label: 'Known compound', icon: 'calendar'}),
    DropdownMenuItem({label: 'Unknown compound', icon: 'unregistered-compound-icon'}),
    DropdownMenuItem({label: 'Custom compound', icon: Text({children: 'Compound glyph'})})
  ]})
]}));
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    for (trigger, kind, semantic, unknown, custom) in [
        (
            "Data icons",
            "data",
            "search",
            "unregistered-data-icon",
            "Data glyph",
        ),
        (
            "Compound icons",
            "compound",
            "calendar",
            "unregistered-compound-icon",
            "Compound glyph",
        ),
    ] {
        app.wait_for(trigger)?;
        app.press(trigger)?;
        app.wait_for(custom)?;
        assert!(!app.screen().shows(semantic));
        assert!(!app.screen().shows(unknown));
        let menu_id = app.screen().id("role:menu")?;
        let nodes = app.screen().layout_nodes();
        let icons: Vec<_> = nodes
            .iter()
            .filter(|node| {
                if node.kind != nsh_core::ViewKind::Canvas {
                    return false;
                }
                let mut cursor = Some(node.id);
                while let Some(id) = cursor {
                    if id == menu_id {
                        return true;
                    }
                    cursor = nodes
                        .iter()
                        .find(|candidate| candidate.id == id)
                        .map(|candidate| candidate.parent)
                        .filter(|&parent| parent != id && parent != 0);
                }
                false
            })
            .collect();
        assert_eq!(
            icons.len(),
            1,
            "only the known semantic name creates an SVG"
        );
        assert_eq!(icons[0].bounds.size.width, px(16.));
        assert_eq!(icons[0].bounds.size.height, px(16.));
        let known = app
            .screen()
            .layout(&format!("text:Known {kind}"))?
            .ok_or_else(|| {
                format!(
                    "Missing known {kind} layout, visible text: {:?}",
                    app.screen().texts()
                )
            })?
            .bounds;
        let empty = app
            .screen()
            .layout(&format!("text:Unknown {kind}"))?
            .unwrap()
            .bounds;
        assert!(
            known.origin.x >= empty.origin.x + px(16.),
            "the known semantic icon occupies its 16-point slot; an unknown name has no slot"
        );
        app.press_key("escape")?;
        app.wait_for_gone(custom, Duration::from_secs(2))?;
    }
    Ok(())
}

#[test]
fn compound_menu_content_fields_render_primitive_react_nodes() -> Result<(), String> {
    let source = r#"
import {mount} from 'nsh';
import {DropdownMenu, DropdownMenuItem, DropdownMenuCheckboxItem, DropdownMenuRadioGroup,
  DropdownMenuRadioItem, DropdownMenuSubMenu, DropdownMenuGroup} from 'astryx-nsh/native';
mount(() => DropdownMenu({button: {label: 'Primitive menu'}, menuMaxHeight: 600,
  header: 'Root text header', footer: 'Root text footer', children: [
    'Root plain child',
    DropdownMenuGroup({title: 'Text group', children: [
      'Group plain child',
      DropdownMenuItem({label: 'Action label', description: 'Action description', endContent: 'Action end'}),
      DropdownMenuCheckboxItem({label: 'Check label', description: 'Check description', endContent: 'Check end', value: false}),
      DropdownMenuRadioGroup({label: 'Radio choices', value: 'one', children: [
        'Radio plain child',
        DropdownMenuRadioItem({value: 'one', label: 'Radio label', description: 'Radio description', endContent: 'Radio end'})
      ]}),
      DropdownMenuSubMenu({label: 'Sub label', description: 'Sub description', endContent: 'Sub end',
        header: 'Sub text header', footer: 'Sub text footer', children: [
          'Sub plain child',
          DropdownMenuItem({label: 'Leaf label'})
        ]
      }),
      DropdownMenuItem({label: 42})
    ]})
  ]
}));
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Primitive menu")?;
    app.press("Primitive menu")?;
    for text in [
        "Root text header",
        "Root text footer",
        "Root plain child",
        "Text group",
        "Group plain child",
        "Action label",
        "Action description",
        "Action end",
        "Check label",
        "Check description",
        "Check end",
        "Radio label",
        "Radio plain child",
        "Radio description",
        "Radio end",
        "Sub label",
        "Sub description",
        "Sub end",
        "42",
    ] {
        app.wait_for(&format!("text:{text}"))?;
    }
    app.press("Sub label")?;
    app.wait_for("Sub text header")?;
    app.wait_for("Sub text footer")?;
    app.wait_for("Sub plain child")?;
    app.wait_for("Leaf label")?;
    app.press_key("escape")?;
    app.wait_for_gone("Leaf label", Duration::from_secs(2))?;
    assert!(app.screen().shows("Sub label"));
    app.press_key("escape")?;
    app.wait_for_gone("Action label", Duration::from_secs(2))
}

#[test]
fn snap_to_window_margin_applies_to_native_layer_surface_and_infotip() -> Result<(), String> {
    let start_js = |source: &str| -> Result<Headless, String> {
        let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
        config.environment.os = Os::MacOs;
        config.environment.idiom = Idiom::Desktop;
        config.ui_sets = vec![astryx_nsh::registry()];
        config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
        Headless::start(config).map_err(|error| error.to_string())
    };
    let make_src = |margin: i32| {
        format!(
            r#"
import {{mount, View, Text, signal, setSnapToWindowMargin}} from 'nsh';
import {{InfoTip, NativeLayerSurface}} from 'astryx-nsh/native';
mount(() => {{
  setSnapToWindowMargin({margin});
  const open = signal(true);
  const anchorNode = signal(null);
  return View({{
    style: {{ width: 800, height: 600, position: 'relative' }},
    children: [
      View({{
        testID: 'edge-anchor',
        ref: el => anchorNode.set(el),
        style: {{ position: 'absolute', left: 0, top: 40, width: 40, height: 24 }},
        children: Text({{ children: 'A' }}),
      }}),
      View({{
        style: {{ position: 'absolute', left: 0, top: 100 }},
        children: InfoTip({{
          label: 'EdgeTip',
          content: View({{
            testID: 'tip-body',
            style: {{ width: 220, height: 40 }},
            children: Text({{ children: 'Help text near left edge' }}),
          }}),
        }}),
      }}),
      NativeLayerSurface({{
        isOpen: open(),
        mode: 'context',
        anchorRef: anchorNode() ?? undefined,
        placement: 'below',
        alignment: 'start',
        offset: 4,
        children: View({{
          testID: 'layer-body',
          style: {{ width: 220, height: 40 }},
          children: Text({{ children: 'Layer near left edge' }}),
        }}),
      }}),
    ],
  }});
}});
"#
        )
    };
    let mut app24 = start_js(&make_src(24))?;
    app24.wait_for("Layer near left edge")?;
    let layer24 = app24
        .screen()
        .layout("id:layer-body")?
        .ok_or("missing layer-body")?;
    app24.press("EdgeTip")?;
    app24.wait_for("Help text near left edge")?;
    let tip24 = app24
        .screen()
        .layout("id:tip-body")?
        .ok_or("missing tip-body")?;

    let mut app0 = start_js(&make_src(0))?;
    app0.wait_for("Layer near left edge")?;
    let layer0 = app0
        .screen()
        .layout("id:layer-body")?
        .ok_or("missing layer-body")?;
    app0.press("EdgeTip")?;
    app0.wait_for("Help text near left edge")?;
    let tip0 = app0
        .screen()
        .layout("id:tip-body")?
        .ok_or("missing tip-body")?;

    assert!(
        (layer24.bounds.origin.x.0 - layer0.bounds.origin.x.0).abs() > 1.0,
        "expected setSnapToWindowMargin(24) vs (0) to affect NativeLayerSurface x (x24={}, x0={})",
        layer24.bounds.origin.x.0,
        layer0.bounds.origin.x.0
    );
    assert!(
        (tip24.bounds.origin.x.0 - tip0.bounds.origin.x.0).abs() > 1.0,
        "expected setSnapToWindowMargin(24) vs (0) to affect InfoTip x (x24={}, x0={})",
        tip24.bounds.origin.x.0,
        tip0.bounds.origin.x.0
    );
    Ok(())
}

#[test]
fn dropdown_menu_closes_when_pressing_same_row_blank_area() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {DropdownMenu} from 'astryx-nsh/native';
mount(() => {
  const open = signal(false);
  return View({
    testID: 'root-col',
    onPress: () => {},
    style: { width: 600, height: 500, flexDirection: 'column', padding: 10 },
    children: [
      DropdownMenu({
        button: { label: 'Actions' },
        get isMenuOpen() { return open(); },
        onOpenChange: next => open.set(next),
        items: [
          { label: 'Rename' },
          { label: 'Delete' },
        ],
      }),
      Text({ get children() { return `open=${open()}`; } }),
    ],
  });
});
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;
    app.wait_for("Actions")?;
    let btn = app
        .screen()
        .layout("role:button")?
        .ok_or("missing Actions button")?;

    app.press("Actions")?;
    app.wait_for("Rename")?;
    app.wait_for("open=true")?;

    let same_row_y = btn.bounds.origin.y.0 + btn.bounds.size.height.0 / 2.0;
    app.press_at("id:root-col", point(px(450.0), px(same_row_y)))?;
    assert!(
        !app.screen().shows("Rename"),
        "expected pressing same-row blank space at (450, {same_row_y}) to close menu"
    );
    Ok(())
}

#[test]
fn native_layer_surface_custom_positioning_does_not_snap_to_old_anchor() -> Result<(), String> {
    let source = r#"
import { mount, signal, View } from "nsh";
import { Button, NativeLayerSurface, Text } from "astryx-nsh/native";
mount(() => {
  const open = signal(false);
  const mode = signal("anchor");
  const anchor = signal(null);
  return View({
    style: { width: 600, height: 420, position: "relative" },
    children: [
      View({
        style: { position: "absolute", left: 20, top: 20, flexDirection: "row", gap: 8 },
        children: [
          Button({ ref: el => anchor.set(el), label: "Open", onClick: () => { mode.set("anchor"); open.set(true); } }),
          Button({ label: "CustomOnly", onClick: () => mode.set("custom") }),
          Button({ label: "CustomAndClose", onClick: () => { mode.set("custom"); open.set(false); } }),
          Button({ label: "Close", onClick: () => open.set(false) }),
        ],
      }),
      NativeLayerSurface({
        get isOpen() { return open(); },
        mode: "context",
        get anchorRef() { return anchor() ?? undefined; },
        get positioning() { return mode(); },
        placement: "below",
        alignment: "start",
        offset: 6,
        role: "dialog",
        label: "DirectLayer",
        get style() {
          return mode() === "custom"
            ? { position: "absolute", left: 280, top: 210, width: 140, height: 60 }
            : { width: 140, height: 60 };
        },
        children: View({
          testID: "direct-layer",
          style: { width: 140, height: 60 },
          children: Text({ children: "DirectBody" }),
        }),
      }),
    ],
  });
});
"#;
    let mut config = EngineConfig::new(nsh_engine::Bundle::source(source.to_owned()));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.ui_sets = vec![astryx_nsh::registry()];
    config.clock = nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH);
    let mut app = Headless::start(config).map_err(|error| error.to_string())?;

    app.wait_for("Open")?;
    app.press("Open")?;
    app.wait_for("DirectBody")?;
    let anchored = app
        .screen()
        .layout("id:direct-layer")?
        .ok_or("missing anchored DirectLayer")?;
    assert!(
        (anchored.bounds.origin.x.0 - 20.0).abs() < 4.0,
        "expected anchored layer x near 20, got {:?}",
        anchored.bounds
    );

    app.press("CustomOnly")?;
    let custom_open = app
        .screen()
        .layout("id:direct-layer")?
        .ok_or("missing custom DirectLayer")?;
    assert!(
        (custom_open.bounds.origin.x.0 - 280.0).abs() < 4.0
            && (custom_open.bounds.origin.y.0 - 210.0).abs() < 4.0,
        "expected custom open layer near (280, 210), got {:?}",
        custom_open.bounds
    );
    app.press("Close")?;
    app.wait_for_gone("DirectBody", Duration::from_secs(2))?;

    app.press("Open")?;
    app.wait_for("DirectBody")?;
    let reopened = app
        .screen()
        .layout("id:direct-layer")?
        .ok_or("missing reopened DirectLayer")?;
    assert!(
        (reopened.bounds.origin.x.0 - 20.0).abs() < 4.0,
        "expected reopened anchored layer x near 20, got {:?}",
        reopened.bounds
    );
    app.press("CustomAndClose")?;
    app.wait_for_gone("DirectBody", Duration::from_secs(2))?;

    app.press("CustomOnly")?;
    app.press("Open")?;
    app.wait_for("DirectBody")?;
    let reanchored = app
        .screen()
        .layout("id:direct-layer")?
        .ok_or("missing re-anchored DirectLayer")?;
    assert!(
        (reanchored.bounds.origin.x.0 - 20.0).abs() < 4.0,
        "expected re-anchored layer x near 20, got {:?}",
        reanchored.bounds
    );
    Ok(())
}
