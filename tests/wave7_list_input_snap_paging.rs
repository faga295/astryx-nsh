#![cfg(not(target_arch = "wasm32"))]

//! Wave 7 regression tests for ListInput and SnapPaging.

use astryx_nsh::{
    InputStatus, InputStatusType, ListInputChange, ListInputColumn, ListInputItem,
    ListInputReorder, ListInputReorderable, SnapPageMode, SnapPagingItem, SnapPagingOptions,
    SyncCallbackProp, button, create_snap_paging, items_span, list_input, nearest_stop,
    page_for_release, snap_pages, text, view_pages,
};
use nsh_core::{
    geometry::{px, size},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::{Bundle, EngineConfig};
use nsh_testing::{Headless, windowed_root};
use std::time::Duration;

fn start_js(source: &str) -> Result<Headless, String> {
    let mut config = EngineConfig::new(Bundle::source(source.to_owned()));
    config.ui_sets = vec![astryx_nsh::registry()];
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.environment.window = size(px(900.), px(900.));
    config.viewport = size(px(900.), px(900.));
    Headless::start(config).map_err(|error| error.to_string())
}

fn item(id: &str, name: &str, email: &str) -> ListInputItem {
    ListInputItem {
        id: id.to_owned().into(),
        fields: vec![name.to_owned().into(), email.to_owned().into()],
    }
}

#[component]
fn RustListInputScene() -> impl IntoElement {
    let value = signal(vec![item("g1", "Ada", "ada@example.com")]);
    let events = signal(SharedString::from("none"));
    let changes = signal(0_u32);
    let next_id = stored(2_u64);

    let on_change = SyncCallbackProp::new({
        let events = events;
        let changes = changes;
        move |(next, change): (Vec<ListInputItem>, ListInputChange)| {
            value.set(next);
            changes.update(|count| *count += 1);
            events.set(
                match change.change_type {
                    astryx_nsh::ListInputChangeType::Add => {
                        format!("add:{}:{}", change.item.id, change.index)
                    }
                    astryx_nsh::ListInputChangeType::Remove => {
                        format!("remove:{}:{}", change.item.id, change.index)
                    }
                    astryx_nsh::ListInputChangeType::Update => {
                        format!("update:{}:{}", change.item.id, change.index)
                    }
                }
                .into(),
            );
        }
    });
    let create_item = SyncCallbackProp::new({
        let next_id = next_id;
        move |()| {
            let id = next_id.with(|next| {
                let value = *next;
                *next += 1;
                value
            });
            item(&format!("g{id}"), "", "")
        }
    });
    let reorderable = ListInputReorderable::new(SyncCallbackProp::new({
        let events = events;
        let value = value;
        move |movement: ListInputReorder| {
            let current = value.get_untracked();
            let Some(index) = current.iter().position(|guest| guest.id == movement.key) else {
                return;
            };
            let moved = current[index].clone();
            let mut next: Vec<_> = current
                .into_iter()
                .filter(|guest| guest.id != movement.key)
                .collect();
            let to = (movement.to as usize).min(next.len());
            next.insert(to, moved);
            value.set(next);
            events.set(format!("reorder:{}:{}", movement.key, movement.to).into());
        }
    }));

    view().p(px(24.)).gap(px(12.)).child(
        list_input()
            .label("Guests")
            .item_name("guest")
            .value(value)
            .columns(vec![
                ListInputColumn::new("name", "Name"),
                ListInputColumn::new("email", "Email"),
            ])
            .max_items(Some(2))
            .status(move || {
                value
                    .get()
                    .iter()
                    .any(|guest| guest.fields.first().is_none_or(|name| name.trim().is_empty()))
                    .then(|| InputStatus {
                        r#type: InputStatusType::Error,
                        message: Some("Every guest needs a name.".into()),
                    })
            })
            .on_change(Some(on_change))
            .create_item(Some(create_item))
            .reorderable(Some(reorderable)),
    )
    .child(text(move || {
        format!(
            "Count={} Changes={} Events={}",
            value.get().len(),
            changes.get(),
            events.get()
        )
    }))
}

#[test]
fn rust_list_input_adds_renames_reorders_removes_and_limits() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustListInputScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.), px(900.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;

    app.wait_for("Count=1 Changes=0 Events=none")?;
    app.wait_for("role:textbox[Name · guest 1]")?;

    app.press("role:button[Add guest]")?;
    app.wait_for("Count=2 Changes=1 Events=add:g2:1")?;
    app.wait_for("role:textbox[Name · guest 2]")?;
    app.wait_for("Every guest needs a name.")?;

    // Add is disabled at maxItems=2: focusable, announces Disabled, absorbs press.
    let add_a11y = app
        .screen()
        .accessibility(Some("role:button[Add guest]"))?
        .expect("Add guest accessibility");
    assert!(
        add_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Disabled"),
        "disabled standalone Add guest Button must announce Disabled: {add_a11y:?}"
    );
    app.press("role:button[Add guest]")?;
    app.wait_for("Count=2 Changes=1 Events=add:g2:1")?;

    // Editing publishes an update change.
    app.type_text("role:textbox[Name · guest 2]", "G")?;
    app.wait_for("Count=2 Changes=2 Events=update:g2:1")?;
    assert_eq!(
        app.screen().input_text("role:textbox[Name · guest 2]")?,
        Some("G")
    );
    app.press_key("return")?;

    // Escape restores the field value from before the current edit.
    app.type_text("role:textbox[Name · guest 2]", "X")?;
    app.wait_for("Count=2 Changes=3 Events=update:g2:1")?;
    app.press_key("escape")?;
    app.wait_for("Count=2 Changes=4 Events=update:g2:1")?;
    assert_eq!(
        app.screen().input_text("role:textbox[Name · guest 2]")?,
        Some("G")
    );

    // Move up publishes a reorder callback.
    app.press("role:button[Move guest 2 up]")?;
    app.wait_for("Count=2 Changes=4 Events=reorder:g2:0")?;

    // Remove restores focus to the neighboring record's remove button.
    app.press("role:button[Remove guest 1]")?;
    app.wait_for("Count=1 Changes=5 Events=remove:g2:0")?;
    app.wait_for("role:textbox[Name · guest 1]")?;
    app.wait_for("role:button[Remove guest 1]")?;

    // Removing the final record shows the compact empty state.
    app.press("role:button[Remove guest 1]")?;
    app.wait_for("Count=0 Changes=6 Events=remove:g1:0")?;
    app.wait_for("No guest")?;
    Ok(())
}

#[component]
fn RustSnapPagingPendingModeScene() -> impl IntoElement {
    let log = signal(SharedString::from("init"));
    let page = signal(-1_i32);
    let late = signal(0_u32);
    let after_destroy = signal(false);
    let paging = create_snap_paging(SnapPagingOptions {
        pages: Some(SnapPageMode::View),
        item_count: Some(6),
        item_width: Some(160.0),
        gap: Some(12.0),
        viewport_width: Some(336.0),
        padding_start: None,
        padding_end: None,
        on_page_change: Some(SyncCallbackProp::sync(move |next: u32| {
            page.set(next as i32);
            if after_destroy.get_untracked() {
                late.update(|count| *count += 1);
            }
        })),
        on_settle: Some(SyncCallbackProp::sync(move |next: u32| {
            page.set(next as i32);
            if after_destroy.get_untracked() {
                late.update(|count| *count += 1);
            }
        })),
    });
    let run = {
        let paging = paging.clone();
        move || {
            paging.begin_pan();
            paging.set_pages(SnapPageMode::Item);
            paging.pan_to(-10.0);
            paging.end_pan(0.0);
            log.set(format!("started pages={}", paging.page_count()).into());
        }
    };
    let report = {
        let paging = paging.clone();
        move || {
            log.set(
                format!(
                    "after pages={} current={}",
                    paging.page_count(),
                    paging.current_page()
                )
                .into(),
            );
        }
    };
    let nav_destroy = {
        let paging = paging.clone();
        move || {
            paging.go_to_page(1, Some(false));
            paging.destroy();
            after_destroy.set(true);
            log.set("nav done".into());
        }
    };
    view().p(px(24.)).gap(px(8.)).child(
        view()
            .flex_row()
            .gap(px(8.))
            .child(text(move || format!("pending {}", log.get())))
            .child(text(move || format!("page={}", page.get())))
            .child(text(move || format!("late={}", late.get())))
            .child(button("Run deferred mode").on_click(run))
            .child(button("Report deferred mode").on_click(report))
            .child(button("Nav then destroy").on_click(nav_destroy)),
    )
}

#[test]
fn rust_snap_paging_flushes_deferred_mode_and_guards_callbacks() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustSnapPagingPendingModeScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.), px(900.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("pending init")?;
    app.press("role:button[Run deferred mode]")?;
    app.wait_for("pending started pages=3")?;
    app.wait_for("page=0")?;
    app.press("role:button[Report deferred mode]")?;
    app.wait_for("pending after pages=5 current=0")?;
    app.press("role:button[Nav then destroy]")?;
    app.wait_for("pending nav done")?;
    app.wait_for("page=1")?;
    app.wait_for("late=0")?;
    Ok(())
}

#[test]
fn rust_snap_paging_math_matches_upstream() {
    assert_eq!(nearest_stop(&[0.0, 103.0, 205.0], 120.0), 103.0);
    assert_eq!(nearest_stop(&[], 42.0), 42.0);

    let stops = vec![0.0, 103.0, 206.0, 309.0, 412.0];
    assert_eq!(view_pages(&stops, 0, 300.0), vec![0.0, 309.0, 412.0]);

    let items = vec![
        SnapPagingItem { start: 0.0, end: 100.0 },
        SnapPagingItem { start: 100.0, end: 200.0 },
        SnapPagingItem { start: 200.0, end: 300.0 },
        SnapPagingItem { start: 300.0, end: 400.0 },
        SnapPagingItem { start: 349.8, end: 449.8 },
    ];
    let pages = snap_pages(&items, 0.0, 350.0, 0.0);
    assert_eq!(pages.stops, vec![0.0, 100.0, 200.0, 349.8]);
    assert_eq!(pages.skipped, vec![3]);

    // End-page rule without the close final stop keeps every stop.
    let regular = snap_pages(&items[..4], 0.0, 350.0, 0.0);
    assert_eq!(regular.stops, vec![0.0, 100.0, 200.0, 300.0]);

    assert_eq!(items_span(&items, 1.0), 449.8);
    assert_eq!(items_span(&items, 2.0), 224.9);

    // UIKit paging release: nearest page, flick direction, and return to start.
    let pages = vec![0.0, 344.0, 684.0];
    assert_eq!(page_for_release(&pages, 100.0, 0.0, 0), 0);
    assert_eq!(page_for_release(&pages, 250.0, 0.0, 0), 1);
    assert_eq!(page_for_release(&pages, 20.0, 600.0, 0), 1);
    assert_eq!(page_for_release(&pages, 650.0, -600.0, 1), 1);
    assert_eq!(page_for_release(&pages, 481.6, -600.0, 1), 1);
    assert_eq!(page_for_release(&pages, 584.8, -50.0, 1), 1);
    assert_eq!(page_for_release(&pages, 103.2, 600.0, 1), 1);
    assert_eq!(page_for_release(&pages, 103.2, 50.0, 1), 1);
    assert_eq!(page_for_release(&pages, 584.8, 0.0, 1), 2);
    assert_eq!(page_for_release(&pages, 560.0, 600.0, 1), 2);
    assert_eq!(page_for_release(&pages, 40.0, -600.0, 1), 0);
    assert_eq!(page_for_release(&pages, 690.0, 600.0, 2), 2);
}

#[component]
fn RustSnapPagingScene() -> impl IntoElement {
    let log = signal(SharedString::from("init"));
    let paging = create_snap_paging(SnapPagingOptions {
        pages: Some(SnapPageMode::View),
        item_count: Some(6),
        item_width: Some(160.0),
        gap: Some(12.0),
        viewport_width: Some(336.0),
        padding_start: None,
        padding_end: None,
        on_page_change: None,
        on_settle: None,
    });
    let next = {
        let paging = paging.clone();
        let log = log;
        move || {
            paging.next(Some(false));
            log.set(
                format!(
                    "page={} pages={} pos={}",
                    paging.current_page(),
                    paging.page_count(),
                    paging.position()
                )
                .into(),
            );
        }
    };
    let mode = {
        let paging = paging.clone();
        let log = log;
        move || {
            paging.set_pages(SnapPageMode::Item);
            log.set(format!("pages={} stops={}", paging.page_count(), paging.stops().len()).into());
        }
    };
    let drag = {
        let paging = paging.clone();
        let log = log;
        move || {
            paging.begin_pan();
            paging.pan_to(-40.0);
            let pos = paging.position();
            log.set(format!("dragging pos={}", pos.round() as i32).into());
        }
    };
    let flick = {
        let paging = paging.clone();
        let log = log;
        move || {
            paging.begin_pan();
            paging.pan_to(-30.0);
            paging.end_pan(900.0);
            log.set(
                format!(
                    "flick page={} target={}",
                    paging.current_page(),
                    paging.target_position().round() as i32
                )
                .into(),
            );
        }
    };
    let destroy_next = {
        let paging = paging.clone();
        let log = log;
        move || {
            paging.destroy();
            paging.next(Some(false));
            paging.scroll_to(0.0, Some(false));
            let _ = paging.stops();
            log.set(format!("after destroy page={}", paging.current_page()).into());
        }
    };
    view().p(px(24.)).gap(px(8.)).child(
        view()
            .flex_row()
            .gap(px(8.))
            .child(text(move || format!("snap {}", log.get())))
            .child(button("Next page").on_click(next))
            .child(button("Item paging").on_click(mode))
            .child(button("Drag").on_click(drag))
            .child(button("Flick").on_click(flick))
            .child(button("Destroy next").on_click(destroy_next)),
    )
}

#[test]
fn rust_snap_paging_controller_stepps_pages_and_geometry() -> Result<(), String> {
    let mut config = EngineConfig::new(windowed_root::<RustSnapPagingScene>());
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.viewport = size(px(900.), px(900.));
    let mut app = Headless::start(config).map_err(|e| e.to_string())?;
    app.wait_for("snap init")?;
    app.press("role:button[Next page]")?;
    app.wait_for("snap page=1 pages=3 pos=344")?;
    app.press("role:button[Item paging]")?;
    app.wait_for("snap pages=5 stops=5")?;
    app.press("role:button[Next page]")?;
    app.wait_for("snap page=3 pages=5 pos=516")?;
    app.press("role:button[Drag]")?;
    app.wait_for("snap dragging pos=556")?;
    app.press("role:button[Flick]")?;
    app.wait_for("snap flick page=4 target=684")?;
    app.press("role:button[Destroy next]")?;
    app.wait_for("snap after destroy page=4")?;
    Ok(())
}

#[test]
fn js_list_input_adds_edits_reorders_removes_and_validates() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {ListInput} from 'astryx-nsh/native';
mount(() => {
  const items = signal([
    {id: 'a', fields: ['Ada', 'ada@example.com']},
    {id: 'b', fields: ['Grace', 'grace@example.com']},
  ]);
  const events = signal('none');
  let nextId = 3;
  const reorderable = {
    onReorder: ({key, to}) => {
      const current = items();
      const moved = current.find(item => item.id === key);
      const rest = current.filter(item => item.id !== key);
      rest.splice(to, 0, moved);
      items.set(rest);
      events.set(`reorder:${key}:${to}`);
    },
  };
  return View({children: [
    ListInput({
      label: 'Guests',
      description: 'Invite list',
      itemName: 'guest',
      columns: [{key: 'name', header: 'Name'}, {key: 'email', header: 'Email'}],
      maxItems: 3,
      get value() { return items(); },
      createItem: () => ({id: `g${nextId++}`, fields: ['', '']}),
      onChange: (next, change) => {
        items.set(next);
        events.set(`${change.type}:${change.item.id}:${change.index}:${change.columnKey ?? ''}`);
      },
      getItemStatus: guest => guest.fields[0].trim() === '' ? {type: 'error', message: 'Name is required.'} : null,
      getFieldStatus: (guest, columnKey) => columnKey === 'email' && guest.fields[1] === 'bad'
        ? {type: 'warning', message: 'Email looks incomplete.'}
        : null,
      reorderable,
      get status() {
        return items().some(guest => guest.fields[0].trim() === '')
          ? {type: 'error', message: 'Every guest needs a name.'}
          : null;
      },
    }),
    Text({get children() {
      return `Count=${items().length} Names=${items().map(item => item.fields[0]).join('|')} Events=${events()}`;
    }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("Count=2 Names=Ada|Grace Events=none")?;
    app.wait_for("role:textbox[Name · guest 1]")?;

    app.press("role:button[Add guest]")?;
    app.wait_for("Count=3 Names=Ada|Grace| Events=add:g3:2:")?;
    app.wait_for("Every guest needs a name.")?;
    app.wait_for("Name is required.")?;

    // Limit reached: Add remains focusable, announces Disabled, and does nothing.
    let add_a11y = app
        .screen()
        .accessibility(Some("role:button[Add guest]"))?
        .expect("Add guest accessibility");
    assert!(
        add_a11y
            .description
            .as_deref()
            .unwrap_or_default()
            .contains("Disabled"),
        "disabled standalone Add guest Button must announce Disabled: {add_a11y:?}"
    );
    app.press("role:button[Add guest]")?;
    app.wait_for("Count=3 Names=Ada|Grace| Events=add:g3:2:")?;

    app.type_text("role:textbox[Name · guest 3]", "Lin")?;
    app.wait_for("Count=3 Names=Ada|Grace|Lin Events=update:g3:2:name")?;
    app.wait_for_gone("Every guest needs a name.", Duration::from_secs(1))?;
    app.press_key("return")?;

    // Field warning exposes a focusable details tooltip; Escape restores the
    // entire row baseline across columns while keeping the committed name.
    app.type_text("role:textbox[Email · guest 3]", "bad")?;
    app.wait_for("Count=3 Names=Ada|Grace|Lin Events=update:g3:2:email")?;
    app.wait_for("role:button[Warning details]")?;
    let warning = app
        .screen()
        .accessibility_description("role:button[Warning details]")?
        .unwrap_or_default();
    assert!(warning.contains("Email looks incomplete."), "{warning}");
    app.press_key("escape")?;
    app.wait(Duration::from_millis(80))?;
    assert_eq!(
        app.screen().input_text("role:textbox[Email · guest 3]")?,
        Some("")
    );
    assert_eq!(
        app.screen().input_text("role:textbox[Name · guest 3]")?,
        Some("Lin")
    );

    // Escape restores the field value before the edit, and a second Escape
    // keeps working because the baseline is retained.
    app.type_text("role:textbox[Name · guest 3]", "Z")?;
    app.wait_for("Count=3 Names=Ada|Grace|LinZ Events=update:g3:2:name")?;
    app.press_key("escape")?;
    app.wait_for("Count=3 Names=Ada|Grace|Lin Events=update:g3:2:name")?;
    app.type_text("role:textbox[Name · guest 3]", "Q")?;
    app.wait_for("Count=3 Names=Ada|Grace|LinQ Events=update:g3:2:name")?;
    app.press_key("escape")?;
    app.wait_for("Count=3 Names=Ada|Grace|Lin Events=update:g3:2:name")?;

    app.press("role:button[Move guest 2 up]")?;
    app.wait_for("Count=3 Names=Grace|Ada|Lin Events=reorder:b:0")?;

    app.press("role:button[Remove guest 2]")?;
    app.wait_for("Count=2 Names=Grace|Lin Events=remove:a:1:")?;

    // Remove the rest to verify the empty state and re-adding.
    app.press("role:button[Remove guest 1]")?;
    app.wait_for("Count=1 Names=Lin Events=remove:b:0:")?;
    app.press("role:button[Remove guest 1]")?;
    app.wait_for("Count=0 Names= Events=remove:g3:0:")?;
    app.wait_for("No guest")?;
    app.press("role:button[Add guest]")?;
    app.wait_for("Count=1 Names= Events=add:g4:0:")?;
    app.wait_for("role:textbox[Name · guest 1]")?;
    Ok(())
}

#[test]
fn js_list_input_focus_restoration_with_focused_field_and_removal() -> Result<(), String> {
    let source = r#"
import {mount, View, Text, signal} from 'nsh';
import {ListInput} from 'astryx-nsh/native';
mount(() => {
  const items = signal([
    {id: 'a', fields: ['A']},
    {id: 'b', fields: ['B']},
  ]);
  let nextId = 0;
  return View({children: [
    ListInput({
      label: 'Items',
      itemName: 'item',
      columns: [{key: 'value', header: 'Value'}],
      get value() { return items(); },
      createItem: () => ({id: `new-${nextId++}`, fields: ['']}),
      onChange: next => items.set(next),
    }),
    Text({get children() {
      return `items=${items().map(item => `${item.id}:${item.fields[0]}`).join(',')}`;
    }}),
  ]});
});
"#;
    let mut app = start_js(source)?;
    app.wait_for("items=a:A,b:B")?;
    // Keep focus in the first field while clicking Add: pending focus must
    // still move to the new record's first field.
    app.type_text("role:textbox[Value · item 1]", "X")?;
    app.wait_for("items=a:AX,b:B")?;
    app.press("role:button[Add item]")?;
    app.wait_for("items=a:AX,b:B,new-0:")?;
    app.wait(Duration::from_millis(50))?;
    app.press_key("c")?;
    app.wait_for("items=a:AX,b:B,new-0:c")?;
    // Focus is still in the removed record's field when Remove is clicked;
    // focus moves to the neighbor's remove button, so Enter removes it.
    app.press("role:button[Remove item 3]")?;
    app.wait_for("items=a:AX,b:B")?;
    app.wait(Duration::from_millis(50))?;
    app.press_key("return")?;
    app.wait_for("items=a:AX")?;
    Ok(())
}
