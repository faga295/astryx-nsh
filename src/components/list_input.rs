//! A compact editor for short collections of consistent, simple records.
//!
//! `ListInput` owns list semantics, add/remove controls, reordering, focus
//! restoration, and list/item/field validation placement. It composes the
//! native `Field` group pattern, `EmptyState`, native inputs and button
//! controls so dark-mode contrast and pointer cursors match the rest of the
//! Neutral controls.

use super::{
    button::ButtonVariant,
    checkbox_list::wrap_group_field,
    field::{
        announce_busy, control_border, control_foreground, control_surface, effective_rtl,
        field_props, info_button, inline_row, local, status_border_color, status_icon_color,
    },
};
use crate::{
    ButtonSize, IconSize, InputStatus, InputStatusType, NodeContent, SyncCallbackProp, theme,
};
use nsh_core::{
    AccessibilityState, Cursor, LineHeight, NodeId, WebElement,
    element::{JsObject, SubmitBehavior, announce_for_accessibility, input},
    prelude::*,
};
use std::collections::HashMap;

/// One record in a [`ListInput`]. `fields` match the columns in order.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ListInputItem {
    /// Stable unique key used for focus preservation and reordering.
    pub id: SharedString,
    /// Field values matching `columns` in order.
    pub fields: Vec<SharedString>,
}

impl ListInputItem {
    /// Make a record with a stable key and ordered field values.
    pub fn new(
        id: impl ToString,
        fields: impl IntoIterator<Item = impl ToString>,
    ) -> Self {
        Self {
            id: id.to_string().into(),
            fields: fields
                .into_iter()
                .map(|field| field.to_string().into())
                .collect(),
        }
    }

    fn field(&self, index: usize) -> SharedString {
        self.fields.get(index).cloned().unwrap_or_default()
    }
}

/// One column definition: a stable key and its visible header.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ListInputColumn {
    /// Stable column identifier, passed in update changes.
    pub key: SharedString,
    /// Column header shown above the records.
    pub header: SharedString,
    /// Optional fixed column width in points.
    #[prop(skip_none)]
    pub width: Option<f32>,
}

impl ListInputColumn {
    /// Make a column with a key and visible header.
    pub fn new(key: impl ToString, header: impl ToString) -> Self {
        Self {
            key: key.to_string().into(),
            header: header.to_string().into(),
            width: None,
        }
    }

    /// Set a fixed width in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

/// The mutation that produced a [`ListInputChange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum ListInputChangeType {
    /// A record was added.
    #[prop(rename = "add")]
    Add,
    /// A field of a record was edited.
    #[prop(rename = "update")]
    Update,
    /// A record was removed.
    #[prop(rename = "remove")]
    Remove,
}

/// One record mutation reported to `onChange`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ListInputChange {
    /// The kind of mutation.
    #[prop(rename = "type")]
    pub change_type: ListInputChangeType,
    /// The affected record.
    pub item: ListInputItem,
    /// The record's value before an update.
    #[prop(skip_none)]
    pub previous_item: Option<ListInputItem>,
    /// The affected record's index in the previous value.
    pub index: u32,
    /// The edited column key for an update.
    #[prop(skip_none)]
    pub column_key: Option<SharedString>,
}

/// One committed reorder move: the moved record's key and its index after the
/// move.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ListInputReorder {
    /// The moved record's stable key.
    pub key: SharedString,
    /// Its index in the value after the move.
    pub to: u32,
}

/// Callbacks that make records reorderable.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ListInputReorderable {
    /// Receives each committed move.
    #[prop(skip_none)]
    pub on_reorder: Option<SyncCallbackProp<ListInputReorder>>,
    /// Decides which records may move; others keep their place.
    #[prop(skip_none)]
    pub is_reorderable: Option<SyncCallbackProp<SharedString, bool>>,
}

impl ListInputReorderable {
    /// Make a reorderable configuration with an `onReorder` callback.
    pub fn new(on_reorder: SyncCallbackProp<ListInputReorder>) -> Self {
        Self {
            on_reorder: Some(on_reorder),
            is_reorderable: None,
        }
    }

    /// Restrict which records may move.
    pub fn is_reorderable(mut self, predicate: SyncCallbackProp<SharedString, bool>) -> Self {
        self.is_reorderable = Some(predicate);
        self
    }
}

field_props!(ListInputProps {
    /// Controlled records.
    pub value: Prop<Vec<ListInputItem>>,
    /// Called with the next value and mutation detail after every add, edit or
    /// remove.
    pub on_change: Prop<Option<SyncCallbackProp<(Vec<ListInputItem>, ListInputChange)>>>,
    /// Creates a new record when the Add action is used. Without it, Add makes
    /// a blank record with a generated key.
    pub create_item: Prop<Option<SyncCallbackProp<(), ListInputItem>>>,
    /// Column definitions and headers. Defaults to one "Value" column.
    #[prop(default)]
    pub columns: Prop<Vec<ListInputColumn>>,
    /// Singular noun used in action labels and announcements.
    pub item_name: Prop<Option<SharedString>>,
    /// Returns validation status for a complete record.
    pub get_item_status: Prop<Option<SyncCallbackProp<(ListInputItem, u32), Option<InputStatus>>>>,
    /// Returns validation status for one field.
    pub get_field_status: Prop<
        Option<SyncCallbackProp<(ListInputItem, SharedString, u32), Option<InputStatus>>>,
    >,
    /// Makes records reorderable.
    pub reorderable: Prop<Option<ListInputReorderable>>,
    /// Maximum number of records that can be added. Reaching it disables Add
    /// without removing it.
    pub max_items: Prop<Option<u32>>,
    /// Marks the collection busy and prevents mutations.
    #[prop(default)]
    pub is_loading: Prop<bool>,
});

type FocusSnapshot = Option<(String, usize)>;

#[derive(Clone, PartialEq, Eq)]
enum PendingFocus {
    Add {
        key: String,
        focus_origin: FocusSnapshot,
    },
    Remove {
        removed_key: String,
        removed_index: usize,
        preferred_key: Option<String>,
        focus_origin: FocusSnapshot,
    },
    Move {
        key: String,
        from_index: usize,
        target_index: usize,
        prefer_up: bool,
        focus_origin: FocusSnapshot,
    },
}

#[derive(Clone, Copy)]
struct ListInputCtx {
    value: Prop<Vec<ListInputItem>>,
    on_change: Prop<Option<SyncCallbackProp<(Vec<ListInputItem>, ListInputChange)>>>,
    create_item: Prop<Option<SyncCallbackProp<(), ListInputItem>>>,
    columns: Prop<Vec<ListInputColumn>>,
    item_name: Prop<Option<SharedString>>,
    reorderable: Prop<Option<ListInputReorderable>>,
    max_items: Prop<Option<u32>>,
    is_disabled: Prop<bool>,
    is_loading: Prop<bool>,
    owner: Owner,
    field_refs: Signal<HashMap<String, Vec<ElementRef>>>,
    remove_refs: Signal<HashMap<String, ElementRef>>,
    move_refs: Signal<HashMap<String, (ElementRef, ElementRef)>>,
    add_ref: ElementRef,
    pending_focus: Signal<Option<PendingFocus>>,
    focused_field: Signal<Option<(String, usize)>>,
    edit_base: Signal<HashMap<String, Vec<SharedString>>>,
    item_statuses: Signal<HashMap<String, Option<InputStatus>>>,
    field_statuses: Signal<HashMap<(String, usize), Option<InputStatus>>>,
    reorder_allowed: Signal<HashMap<String, bool>>,
    next_id: Stored<u64>,
}

fn label_with_position(
    en_verb: &'static str,
    zh_verb: &'static str,
    name: &SharedString,
    position: usize,
) -> SharedString {
    let verb = local(en_verb, zh_verb);
    if verb.is_ascii() {
        format!("{verb} {name} {position}").into()
    } else {
        format!("{verb}{name} {position}").into()
    }
}

fn is_chinese_locale() -> bool {
    local("No", "尚未添加") == "尚未添加"
}

fn move_label(up: bool, name: &SharedString, position: usize) -> SharedString {
    if is_chinese_locale() {
        format!("{} {name} {position}", if up { "上移" } else { "下移" }).into()
    } else {
        format!(
            "Move {name} {position} {}",
            if up { "up" } else { "down" }
        )
        .into()
    }
}

impl ListInputCtx {
    fn frozen(self) -> bool {
        self.is_disabled.get() || self.is_loading.get()
    }

    fn item_name(self) -> SharedString {
        self.item_name
            .get()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| local("item", "项").into())
    }

    fn columns(self) -> Vec<ListInputColumn> {
        let columns = self.columns.get();
        if columns.is_empty() {
            vec![ListInputColumn::new(
                "value",
                local("Value", "值").to_owned(),
            )]
        } else {
            columns
        }
    }

    fn emit(self, next: Vec<ListInputItem>, change: ListInputChange) {
        let Some(callback) = self.on_change.get_untracked() else {
            return;
        };
        let done = callback.call((next, change));
        self.owner.run(|| {
            spawn(async move {
                if let Err(error) = done.await {
                    eprintln!("ListInput onChange: {error}");
                }
            });
        });
    }

    fn update_fields(
        self,
        key: &str,
        fields: Vec<SharedString>,
        column_key: Option<SharedString>,
    ) {
        let current = self.value.get_untracked();
        let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
            return;
        };
        let previous = current[index].clone();
        if previous.fields == fields {
            return;
        }
        let mut next_item = previous.clone();
        next_item.fields = fields;
        let mut next = current.clone();
        next[index] = next_item.clone();
        self.emit(
            next,
            ListInputChange {
                change_type: ListInputChangeType::Update,
                item: next_item,
                previous_item: Some(previous),
                index: index as u32,
                column_key,
            },
        );
    }

    fn update_field(
        self,
        key: &str,
        column_index: usize,
        column_key: &SharedString,
        text: SharedString,
    ) {
        let current = self.value.get_untracked();
        let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
            return;
        };
        let previous = current[index].clone();
        if previous.field(column_index) == text {
            return;
        }
        let mut next_item = previous.clone();
        while next_item.fields.len() <= column_index {
            next_item.fields.push(Default::default());
        }
        next_item.fields[column_index] = text;
        let mut next = current.clone();
        next[index] = next_item.clone();
        self.emit(
            next,
            ListInputChange {
                change_type: ListInputChangeType::Update,
                item: next_item,
                previous_item: Some(previous),
                index: index as u32,
                column_key: Some(column_key.clone()),
            },
        );
    }

    fn generate_id(self) -> SharedString {
        let next = self.next_id.with(|next| {
            let value = *next;
            *next += 1;
            value
        });
        format!("list-input-item-{next}").into()
    }

    fn normalize_item(self, mut item: ListInputItem, field_count: usize) -> ListInputItem {
        if item.id.is_empty() {
            item.id = self.generate_id();
        }
        while item.fields.len() < field_count {
            item.fields.push(Default::default());
        }
        item
    }

    fn request_add(self) {
        if self.frozen() {
            return;
        }
        let current = self.value.get_untracked();
        if self
            .max_items
            .get_untracked()
            .is_some_and(|max| current.len() >= max as usize)
        {
            return;
        }
        let field_count = self.columns().len().max(1);
        let callback = self.create_item.get_untracked();
        self.owner.run(|| {
            spawn(async move {
                let mut item = match callback {
                    Some(callback) => match callback.call(()).await {
                        Ok(item) => item,
                        Err(error) => {
                            eprintln!("ListInput createItem: {error}");
                            return;
                        }
                    },
                    None => ListInputItem::default(),
                };
                item = self.normalize_item(item, field_count);
                let current = self.value.get_untracked();
                if self.frozen()
                    || self
                        .max_items
                        .get_untracked()
                        .is_some_and(|max| current.len() >= max as usize)
                {
                    return;
                }
                let index = current.len();
                let key = item.id.to_string();
                let mut next = current;
                next.push(item.clone());
                let focus_origin = self.focused_field.get_untracked();
                self.pending_focus.set(Some(PendingFocus::Add {
                    key,
                    focus_origin,
                }));
                self.emit(
                    next,
                    ListInputChange {
                        change_type: ListInputChangeType::Add,
                        item,
                        previous_item: None,
                        index: index as u32,
                        column_key: None,
                    },
                );
            });
        });
    }

    fn request_remove(self, key: &str) {
        if self.frozen() {
            return;
        }
        let current = self.value.get_untracked();
        let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
            return;
        };
        let removed = current[index].clone();
        let next: Vec<_> = current
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != index)
            .map(|(_, item)| item.clone())
            .collect();
        let preferred_key = next
            .get(index.min(next.len().saturating_sub(1)))
            .map(|item| item.id.to_string());
        let focus_origin = self.focused_field.get_untracked();
        self.pending_focus.set(Some(PendingFocus::Remove {
            removed_key: removed.id.to_string(),
            removed_index: index,
            preferred_key,
            focus_origin,
        }));
        self.edit_base
            .update(|map| { map.remove(&removed.id.to_string()); });
        self.emit(
            next,
            ListInputChange {
                change_type: ListInputChangeType::Remove,
                item: removed,
                previous_item: None,
                index: index as u32,
                column_key: None,
            },
        );
    }

    fn allowed(self, key: &str) -> bool {
        let Some(reorderable) = self.reorderable.get_untracked() else {
            return true;
        };
        if reorderable.is_reorderable.is_none() {
            return true;
        }
        self.reorder_allowed
            .with(|map| map.get(key).copied().unwrap_or(true))
    }

    fn request_move(self, key: &str, delta: i32) {
        if self.frozen() {
            return;
        }
        let Some(reorderable) = self.reorderable.get_untracked() else {
            return;
        };
        let current = self.value.get_untracked();
        let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
            return;
        };
        let target = index as i32 + delta;
        if target < 0 || target as usize >= current.len() {
            return;
        }
        let target = target as usize;
        if !self.allowed(key) || !self.allowed(current[target].id.as_ref()) {
            return;
        }
        let Some(callback) = reorderable.on_reorder else {
            return;
        };
        let focus_origin = self.focused_field.get_untracked();
        self.pending_focus.set(Some(PendingFocus::Move {
            key: current[index].id.to_string(),
            from_index: index,
            target_index: target,
            prefer_up: delta < 0,
            focus_origin,
        }));
        let done = callback.call(ListInputReorder {
            key: current[index].id.clone(),
            to: target as u32,
        });
        self.owner.run(|| {
            spawn(async move {
                if let Err(error) = done.await {
                    eprintln!("ListInput onReorder: {error}");
                }
            });
        });
    }

    fn focus_key(self, key: &str) {
        let key = key.to_owned();
        after_answer(move || {
            let target = self
                .field_refs
                .with(|map| map.get(&key).and_then(|refs| refs.first()).copied());
            if let Some(reference) = target {
                reference.focus();
            }
        });
    }

    fn focus_remove(self, key: &str) {
        let key = key.to_owned();
        after_answer(move || {
            let target = self.remove_refs.with(|map| map.get(&key).copied());
            if let Some(reference) = target {
                reference.focus();
            }
        });
    }

    fn focus_move(self, key: &str, direction: i8) {
        let key = key.to_owned();
        after_answer(move || {
            let target = self.move_refs.with(|map| {
                map.get(&key).map(|(up, down)| if direction < 0 { *up } else { *down })
            });
            match target {
                Some(reference) => reference.focus(),
                None => {
                    let fallback = self
                        .field_refs
                        .with(|map| map.get(&key).and_then(|refs| refs.first()).copied());
                    if let Some(reference) = fallback {
                        reference.focus();
                    }
                }
            }
        });
    }

    fn focus_add(self) {
        let reference = self.add_ref;
        after_answer(move || reference.focus());
    }

    fn focus_next_field(self, key: &str, column_index: usize, column_count: usize) {
        let next_column = column_index + 1;
        if next_column < column_count {
            let target = self.field_refs.with(|map| {
                map.get(key)
                    .and_then(|refs| refs.get(next_column))
                    .copied()
            });
            if let Some(reference) = target {
                after_answer(move || reference.focus());
                return;
            }
        }
        let current = self.value.get_untracked();
        if let Some(index) = current.iter().position(|item| item.id.as_ref() == key) {
            if let Some(next_item) = current.get(index + 1) {
                let next_key = next_item.id.to_string();
                self.focus_key(&next_key);
                return;
            }
        }
        self.focus_add();
    }

    fn commit_edit(self, key: &str) {
        let fields = self
            .value
            .get_untracked()
            .into_iter()
            .find(|item| item.id.as_ref() == key)
            .map(|item| item.fields);
        if let Some(fields) = fields {
            self.edit_base.update(|map| {
                map.insert(key.to_owned(), fields);
            });
        }
    }

    fn cancel_edit(self, key: &str, column_index: usize, column_count: usize) {
        let base = self.edit_base.with(|map| map.get(key).cloned());
        if let Some(fields) = base {
            let column_key = self
                .columns()
                .get(column_index)
                .map(|column| column.key.clone());
            self.update_fields(key, fields, column_key);
        }
        if column_count > 0 {
            let target = self.field_refs.with(|map| {
                map.get(key)
                    .and_then(|refs| refs.get(column_index).or_else(|| refs.first()))
                    .copied()
            });
            if let Some(reference) = target {
                after_answer(move || reference.focus());
                return;
            }
        }
        self.focus_add();
    }
}

fn render_field_input(
    ctx: ListInputCtx,
    item: Memo<ListInputItem>,
    index: ReadSignal<usize>,
    column: ListInputColumn,
    column_index: usize,
    input_ref: ElementRef,
) -> View {
    let key = item.get_untracked().id.to_string();
    let key_for_value = key.clone();
    let key_for_change = key.clone();
    let key_for_focus = key.clone();
    let key_for_blur = key.clone();
    let column_key_for_change = column.key.clone();
    let item_name = move || ctx.item_name();
    let label = {
        let header = column.header.clone();
        move || -> SharedString {
            format!(
                "{} · {} {}",
                header,
                item_name(),
                index.get().saturating_add(1)
            )
            .into()
        }
    };
    let frozen = move || ctx.frozen();
    let field_status = move || {
        let id = item.get().id.to_string();
        ctx.field_statuses
            .with(|map| map.get(&(id, column_index)).cloned().flatten())
    };
    let invalid = move || {
        field_status().is_some_and(|status| status.r#type == InputStatusType::Error)
    };
    let border_color = move || {
        if let Some(status) = field_status() {
            status_border_color(status.r#type)
        } else {
            control_border()
        }
    };
    let placeholder = move || {
        let column = column.header.to_string();
        format!("{} {}", item_name(), column)
    };
    let editor = input()
        .element_ref(&input_ref)
        .role(AccessibilityRole::Textbox)
        .label(label)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid(),
            ..Default::default()
        })
        .optional_accessibility_description(move || {
            field_status().and_then(|status| status.message)
        })
        .disabled(frozen)
        .readonly(frozen)
        .submit_behavior(SubmitBehavior::Submit)
        .min_w(px(0.))
        .flex_1()
        .h(px(30.))
        .p(px(0.))
        .text_size(super::field::body_input_font_size())
        .text_color(move || {
            if frozen() {
                theme::text_disabled()
            } else {
                control_foreground()
            }
        })
        .style_with(|s| s.placeholder_color(theme::text_disabled()))
        .value(move || {
            let _ = &key_for_value;
            item.with(|record| record.field(column_index).to_string())
        })
        .placeholder(placeholder)
        .on_change(move |text: &str| {
            if frozen() {
                return;
            }
            let id = key_for_change.clone();
            ctx.update_field(
                &id,
                column_index,
                &column_key_for_change,
                SharedString::from(text.to_owned()),
            );
        })
        .on_focus(move || {
            ctx.focused_field
                .set(Some((key_for_focus.clone(), column_index)));
        })
        .on_blur(move || {
            let matches = ctx.focused_field.with(|focused| {
                focused
                    .as_ref()
                    .is_some_and(|(focused_key, focused_column)| {
                        focused_key == &key_for_blur && *focused_column == column_index
                    })
            });
            if matches {
                ctx.focused_field.set(None);
            }
        });

    let error_icon = dynamic(move || -> Option<AnyElement> {
        let status = field_status()?;
        let name = match status.r#type {
            InputStatusType::Error => "error",
            InputStatusType::Warning => "warning",
            InputStatusType::Success => "success",
        };
        let message = status
            .message
            .filter(|message| !message.trim().is_empty());
        if let Some(message) = message {
            let status_type = status.r#type;
            let message = stored(message);
            Some(
                info_button(
                    move || {
                        match status_type {
                            InputStatusType::Error => local("Error details", "错误详情"),
                            InputStatusType::Warning => local("Warning details", "警告详情"),
                            InputStatusType::Success => local("Success details", "成功详情"),
                        }
                        .to_owned()
                    },
                    move || message.get(),
                    name,
                    IconSize::Sm,
                    status_icon_color(status_type),
                )
                .into_element(),
            )
        } else {
            Some(
                crate::icon(name)
                    .size(IconSize::Sm)
                    .color(status_icon_color(status.r#type))
                    .into_element(),
            )
        }
    });

    view()
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(6.))
        .min_w(px(0.))
        .flex_1()
        .h(px(34.))
        .px(px(9.))
        .rounded(theme::radius_element())
        .bg(control_surface)
        .border(px(1.))
        .border_color(border_color)
        .focus_within(|s| {
            s.border_color(theme::accent())
                .inset_ring(px(2.))
                .inset_ring_color(super::field::accent_muted())
        })
        .opacity(move || if frozen() { 0.55_f32 } else { 1.0_f32 })
        .style_with(move |s| {
            if frozen() {
                s.cursor(Cursor::Default)
            } else {
                s.cursor(Cursor::Text)
            }
        })
        .child(editor)
        .child(error_icon)
}

fn render_row(
    ctx: ListInputCtx,
    item: Memo<ListInputItem>,
    index: ReadSignal<usize>,
    _host: NodeId,
) -> View {
    let initial = item.get_untracked();
    let key = initial.id.to_string();
    let columns = ctx.columns();
    let column_count = columns.len().max(1);
    let input_refs: Vec<ElementRef> = (0..column_count).map(|_| element_ref()).collect();
    let remove_ref = element_ref();
    let move_up_ref = element_ref();
    let move_down_ref = element_ref();

    ctx.field_refs.update(|map| {
        map.insert(key.clone(), input_refs.clone());
    });
    ctx.remove_refs
        .update(|map| { map.insert(key.clone(), remove_ref); });
    ctx.move_refs.update(|map| {
        map.insert(key.clone(), (move_up_ref, move_down_ref));
    });
    {
        let key = key.clone();
        let input_refs = input_refs.clone();
        cleanup(move || {
            ctx.field_refs.update(|map| {
                if map.get(&key).is_some_and(|refs| refs == &input_refs) {
                    map.remove(&key);
                }
            });
            ctx.remove_refs.update(|map| {
                if map.get(&key) == Some(&remove_ref) {
                    map.remove(&key);
                }
            });
            ctx.move_refs.update(|map| {
                if map.get(&key) == Some(&(move_up_ref, move_down_ref)) {
                    map.remove(&key);
                }
            });
            ctx.edit_base.update(|map| { map.remove(&key); });
            let matches = ctx.focused_field.with(|focused| {
                focused
                    .as_ref()
                    .is_some_and(|(focused_key, _)| focused_key == &key)
            });
            if matches {
                ctx.focused_field.set(None);
            }
        });
    }

    let item_name = move || ctx.item_name();
    let position = move || index.get().saturating_add(1);
    let frozen = move || ctx.frozen();
    let item_key = key.clone();
    let item_status = move || {
        let id = item.get().id.to_string();
        ctx.item_statuses
            .with(|map| map.get(&id).cloned().flatten())
    };

    let mut fields = view()
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(8.))
        .min_w(px(0.))
        .flex_1();
    for (column_index, column) in columns.into_iter().enumerate() {
        let width = column.width;
        let cell = render_field_input(
            ctx,
            item,
            index,
            column,
            column_index,
            input_refs[column_index],
        );
        let cell = if let Some(width) = width {
            view().flex_shrink_0().w(px(width)).child(cell)
        } else {
            cell
        };
        fields = fields.child(cell);
    }

    let remove_button = crate::icon_button(
        move || label_with_position("Remove", "移除", &item_name(), position()),
        NodeContent::new(|| crate::icon("close").size(IconSize::Sm)),
    )
    .variant(ButtonVariant::Ghost)
    .size(Some(ButtonSize::Md))
    .tooltip(move || Some(label_with_position("Remove", "移除", &item_name(), position())))
    .is_disabled(frozen)
    .element_ref(&remove_ref);
    let remove_key = item_key.clone();
    let remove_button = remove_button.on_click(move || {
        ctx.request_remove(&remove_key);
    });

    let mut actions = view()
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_center()
        .gap(px(2.))
        .flex_shrink_0()
        .w(move || {
            px(if ctx.reorderable.get().is_some() {
                100.
            } else {
                32.
            })
        })
        .child(remove_button);

    let reorder_key = item_key.clone();
    let can_move_up = {
        let key = reorder_key.clone();
        move || {
            if frozen()
                || ctx.reorderable.get().is_none()
                || !ctx.allowed(&key)
            {
                return false;
            }
            let current = ctx.value.get();
            let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
                return false;
            };
            index > 0 && ctx.allowed(current[index - 1].id.as_ref())
        }
    };
    let can_move_down = {
        let key = reorder_key.clone();
        move || {
            if frozen()
                || ctx.reorderable.get().is_none()
                || !ctx.allowed(&key)
            {
                return false;
            }
            let current = ctx.value.get();
            let Some(index) = current.iter().position(|item| item.id.as_ref() == key) else {
                return false;
            };
            index + 1 < current.len() && ctx.allowed(current[index + 1].id.as_ref())
        }
    };
    let reorder_visible = move || {
        ctx.reorderable.get().is_some() && ctx.allowed(item.get().id.as_ref())
    };
    let move_up = crate::icon_button(
        move || move_label(true, &item_name(), position()),
        NodeContent::new(|| crate::icon("arrowUp").size(IconSize::Sm)),
    )
    .variant(ButtonVariant::Ghost)
    .size(Some(ButtonSize::Md))
    .tooltip(move || Some(move_label(true, &item_name(), position())))
    .style_when(move || !reorder_visible(), |s| s.hidden())
    .is_disabled(move || !can_move_up())
    .element_ref(&move_up_ref)
    .on_click({
        let key = reorder_key.clone();
        move || ctx.request_move(&key, -1)
    });
    let move_down = crate::icon_button(
        move || move_label(false, &item_name(), position()),
        NodeContent::new(|| {
            crate::icon("arrowDown").size(IconSize::Sm)
        }),
    )
    .variant(ButtonVariant::Ghost)
    .size(Some(ButtonSize::Md))
    .tooltip(move || Some(move_label(false, &item_name(), position())))
    .style_when(move || !reorder_visible(), |s| s.hidden())
    .is_disabled(move || !can_move_down())
    .element_ref(&move_down_ref)
    .on_click({
        let key = reorder_key.clone();
        move || ctx.request_move(&key, 1)
    });
    actions = actions.child(move_up).child(move_down);

    let status_node = dynamic(move || {
        item_status()
            .filter(|status| status.message.as_deref().is_some_and(|m| !m.trim().is_empty()))
            .map(|status| {
                super::field_status::field_status()
                    .status_type(status.r#type)
                    .message(status.message.unwrap_or_default())
                    .variant(crate::FieldStatusVariant::Detached)
            })
    });

    let row_ref = element_ref();
    row_ref.on_focus_in(move || {
        let key = item.get_untracked().id.to_string();
        let fields = ctx
            .value
            .get_untracked()
            .into_iter()
            .find(|item| item.id.as_ref() == key)
            .map(|item| item.fields);
        if let Some(fields) = fields {
            ctx.edit_base.update(|map| {
                map.insert(key, fields);
            });
        }
    });
    let row = view()
        .element_ref(&row_ref)
        .style_with(move |s| inline_row(s, effective_rtl()))
        .items_start()
        .gap(px(8.))
        .p(px(8.))
        .rounded(theme::radius_element())
        .bg(control_surface)
        .text_color(control_foreground)
        .border(px(1.))
        .border_color(move || {
            if item_status().is_some_and(|status| status.r#type == InputStatusType::Error) {
                status_border_color(InputStatusType::Error)
            } else {
                theme::border()
            }
        })
        .opacity(move || if frozen() { 0.8_f32 } else { 1.0_f32 })
        .child(fields)
        .child(actions);

    view()
        .web_element(WebElement::Li)
        .optional_accessibility_description(move || {
            item_status().and_then(|status| status.message)
        })
        .accessibility_state(move || AccessibilityState {
            disabled: ctx.is_disabled.get(),
            invalid: item_status().is_some_and(|status| status.r#type == InputStatusType::Error),
            ..Default::default()
        })
        .flex_col()
        .gap(px(4.))
        .min_w(px(0.))
        .child(row)
        .child(
            view()
                .ps(px(2.))
                .min_w(px(0.))
                .child(status_node),
        )
}

fn columns_signature(columns: &[ListInputColumn]) -> String {
    columns
        .iter()
        .map(|column| {
            format!(
                "{}:{}:{}",
                column.key,
                column.header,
                column
                    .width
                    .map(|width| width.to_string())
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// A compact editor for short collections of consistent, simple records.
#[component]
pub fn ListInput(props: ListInputProps, cx: Scope<NoEvent>) -> impl IntoElement {
    theme::bind_surface_foreground_boundary(|| false);
    let host = cx.__host();
    let owner = Owner::current();
    let field = props.field().with_detached_when(|| true);
    let add_ref = element_ref();
    announce_busy(move || props.is_loading.get());

    let item_statuses = signal(HashMap::<String, Option<InputStatus>>::new());
    let field_statuses = signal(HashMap::<(String, usize), Option<InputStatus>>::new());
    let status_generation = stored(0u64);
    let reorder_allowed = signal(HashMap::<String, bool>::new());
    let reorder_generation = stored(0u64);

    let effective_columns = move || {
        let columns = props.columns.get();
        if columns.is_empty() {
            vec![ListInputColumn::new(
                "value",
                local("Value", "值").to_owned(),
            )]
        } else {
            columns
        }
    };

    effect(move || {
        let items = props.value.get();
        let get_item = props.get_item_status.get();
        let get_field = props.get_field_status.get();
        let columns = effective_columns();
        let generation = status_generation.with(|generation| {
            *generation = generation.wrapping_add(1);
            *generation
        });
        let task = spawn(async move {
            let mut next_item_statuses = HashMap::new();
            if let Some(callback) = get_item {
                for (index, item) in items.iter().enumerate() {
                    if let Ok(status) = callback.call((item.clone(), index as u32)).await {
                        next_item_statuses.insert(item.id.to_string(), status);
                    }
                }
            }
            let mut next_field_statuses = HashMap::new();
            if let Some(callback) = get_field {
                for (index, item) in items.iter().enumerate() {
                    for (column_index, column) in columns.iter().enumerate() {
                        if let Ok(status) = callback
                            .call((item.clone(), column.key.clone(), index as u32))
                            .await
                        {
                            next_field_statuses
                                .insert((item.id.to_string(), column_index), status);
                        }
                    }
                }
            }
            if status_generation.get() == generation {
                item_statuses.set(next_item_statuses);
                field_statuses.set(next_field_statuses);
            }
        });
        cleanup(move || task.cancel());
    });

    effect(move || {
        let items = props.value.get();
        let Some(reorderable) = props.reorderable.get() else {
            reorder_allowed.set(HashMap::new());
            return;
        };
        let Some(predicate) = reorderable.is_reorderable.clone() else {
            reorder_allowed.set(HashMap::new());
            return;
        };
        let generation = reorder_generation.with(|generation| {
            *generation = generation.wrapping_add(1);
            *generation
        });
        let pending: Vec<_> = items
            .into_iter()
            .map(|item| {
                let key = item.id.clone();
                let reply = predicate.call(item.id);
                (key, reply)
            })
            .collect();
        let task = spawn(async move {
            let mut next = HashMap::new();
            for (key, reply) in pending {
                if let Ok(allowed) = reply.await {
                    next.insert(key.to_string(), allowed);
                }
            }
            if reorder_generation.get() == generation {
                reorder_allowed.set(next);
            }
        });
        cleanup(move || task.cancel());
    });

    let ctx = ListInputCtx {
        value: props.value,
        on_change: props.on_change,
        create_item: props.create_item,
        columns: props.columns,
        item_name: props.item_name,
        reorderable: props.reorderable,
        max_items: props.max_items,
        is_disabled: props.is_disabled,
        is_loading: props.is_loading,
        owner,
        field_refs: signal(HashMap::new()),
        remove_refs: signal(HashMap::new()),
        move_refs: signal(HashMap::new()),
        add_ref,
        pending_focus: signal(None),
        focused_field: signal(None),
        edit_base: signal(HashMap::new()),
        item_statuses,
        field_statuses,
        reorder_allowed,
        next_id: stored(1u64),
    };

    effect(move || {
        let Some((key, column_index)) = ctx.focused_field.get() else {
            return;
        };
        if ctx.frozen() {
            return;
        }
        let column_count = ctx.columns().len().max(1);
        let enter_key = key.clone();
        on_key_with(
            "return",
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                for_focus: true,
                ..Default::default()
            },
            move |_| {
                if !ctx.frozen() {
                    ctx.commit_edit(&enter_key);
                    ctx.focus_next_field(&enter_key, column_index, column_count);
                }
            },
        );
        let escape_key = key;
        on_key_with(
            "escape",
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                for_focus: true,
                ..Default::default()
            },
            move |_| {
                if !ctx.frozen() {
                    ctx.cancel_edit(&escape_key, column_index, column_count);
                }
            },
        );
    });

    effect(move || {
        let value = ctx.value.get();
        let pending = ctx.pending_focus.get();
        let Some(pending) = pending else {
            return;
        };
        let current_focus = ctx.focused_field.get_untracked();
        let focus_moved_away = |origin: &FocusSnapshot| -> bool {
            match (origin, &current_focus) {
                (Some(origin), Some(current)) => origin != current,
                (None, Some(_)) => true,
                _ => false,
            }
        };
        match pending {
            PendingFocus::Add {
                key,
                focus_origin,
            } => {
                if let Some(index) = value.iter().position(|item| item.id.as_ref() == key) {
                    ctx.pending_focus.set(None);
                    let name = ctx.item_name();
                    announce_for_accessibility(format!(
                        "{} {} {}",
                        local("Added", "已添加"),
                        name,
                        index + 1
                    ));
                    if !focus_moved_away(&focus_origin) {
                        ctx.focus_key(&key);
                    }
                }
            }
            PendingFocus::Remove {
                removed_key,
                removed_index,
                preferred_key,
                focus_origin,
            } => {
                if !value.iter().any(|item| item.id.as_ref() == removed_key) {
                    ctx.pending_focus.set(None);
                    let name = ctx.item_name();
                    announce_for_accessibility(format!(
                        "{} {} {}",
                        local("Removed", "已移除"),
                        name,
                        removed_index + 1
                    ));
                    let neighbor = preferred_key
                        .and_then(|key| {
                            value
                                .iter()
                                .find(|item| item.id.as_ref() == key)
                                .map(|item| item.id.to_string())
                        })
                        .or_else(|| {
                            value
                                .get(removed_index.min(value.len().saturating_sub(1)))
                                .map(|item| item.id.to_string())
                        });
                    if !focus_moved_away(&focus_origin) {
                        if let Some(neighbor) = neighbor {
                            ctx.focus_remove(&neighbor);
                        } else {
                            ctx.focus_add();
                        }
                    }
                }
            }
            PendingFocus::Move {
                key,
                from_index,
                target_index,
                prefer_up,
                focus_origin,
            } => {
                let Some(current_index) =
                    value.iter().position(|item| item.id.as_ref() == key)
                else {
                    ctx.pending_focus.set(None);
                    return;
                };
                if current_index != from_index {
                    ctx.pending_focus.set(None);
                    let name = ctx.item_name();
                    announce_for_accessibility(format!(
                        "{} {} {}",
                        local("Moved", "已移动"),
                        name,
                        target_index + 1
                    ));
                    if !focus_moved_away(&focus_origin) {
                        let can_up = current_index > 0
                            && ctx.allowed(value[current_index - 1].id.as_ref());
                        let can_down = current_index + 1 < value.len()
                            && ctx.allowed(value[current_index + 1].id.as_ref());
                        if prefer_up && can_up {
                            ctx.focus_move(&key, -1);
                        } else if !prefer_up && can_down {
                            ctx.focus_move(&key, 1);
                        } else if can_up {
                            ctx.focus_move(&key, -1);
                        } else if can_down {
                            ctx.focus_move(&key, 1);
                        } else {
                            ctx.focus_key(&key);
                        }
                    }
                }
            }
        }
    });

    let header = dynamic(move || {
        let columns = effective_columns();
        let has_items = !props.value.get().is_empty();
        has_items.then(|| {
            let mut row = view()
                .style_with(move |s| inline_row(s, effective_rtl()))
                .items_center()
                .gap(px(8.))
                .px(px(9.))
                .mb(px(-2.))
                .accessibility_elements_hidden(true);
            for column in columns {
                let width = column.width;
                let cell = view()
                    .min_w(px(0.))
                    .child(
                        text(column.header)
                            .text_color(control_foreground)
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(16.)))
                            .font_weight(FontWeight::MEDIUM),
                    );
                let cell = if let Some(width) = width {
                    cell.flex_shrink_0().w(px(width))
                } else {
                    cell.flex_1()
                };
                row = row.child(cell);
            }
            row.child(
                view()
                    .w(px(if props.reorderable.get().is_some() {
                        100.
                    } else {
                        32.
                    }))
                    .flex_shrink_0(),
            )
        })
    });

    let empty = dynamic(move || {
        if !props.value.get().is_empty() {
            return None;
        }
        let item_name = ctx.item_name();
        let zh = is_chinese_locale();
        let title = if zh {
            format!("尚未添加{item_name}")
        } else {
            format!("No {item_name}")
        };
        let description = if zh {
            format!("使用“添加{item_name}”添加第一项。")
        } else {
            format!("Use Add {item_name} to add the first one.")
        };
        Some(
            view().web_element(WebElement::Li).child(
                crate::empty_state(title)
                    .description(description)
                    .is_compact(true),
            ),
        )
    });

    let rows = each(
        move || {
            let columns = ctx.columns();
            let signature = columns_signature(&columns);
            ctx.value
                .get()
                .into_iter()
                .map(|item| (item, signature.clone()))
                .collect::<Vec<_>>()
        },
        |entry| format!("{}:{}", entry.0.id, entry.1),
        move |entry, index| {
            let item = computed(move || entry.with(|(item, _)| item.clone()));
            render_row(ctx, item, index, host)
        },
    );

    let item_name = props.item_name;
    let add_disabled = move || {
        ctx.is_disabled.get()
            || ctx
                .max_items
                .get()
                .is_some_and(|max| ctx.value.get().len() >= max as usize)
    };
    let add_label = move || -> SharedString {
        let name = item_name
            .get()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| local("item", "项").into());
        if is_chinese_locale() {
            format!("添加{name}").into()
        } else {
            format!("Add {name}").into()
        }
    };
    let add_button = crate::button(add_label)
        .variant(ButtonVariant::Secondary)
        .size(Some(ButtonSize::Md))
        .width(Some(DefiniteLength::from(relative(1.0))))
        .is_disabled(add_disabled)
        .is_loading(props.is_loading)
        .element_ref(&add_ref)
        .on_click(move || ctx.request_add());

    let group = view()
        .role(AccessibilityRole::Group)
        .label(move || field.name())
        .optional_accessibility_description(move || field.description(None, false))
        .accessibility_state(move || AccessibilityState {
            disabled: props.is_disabled.get(),
            busy: props.is_loading.get(),
            ..Default::default()
        })
        .style_with(|s| s.min_w(px(0.)).w(relative(1.0)))
        .flex_col()
        .gap(px(8.))
        .child(header)
        .child(
            view()
                .role(AccessibilityRole::List)
                .web_element(WebElement::Ol)
                .label(move || field.name())
                .flex_col()
                .gap(px(8.))
                .min_w(px(0.))
                .child(rows)
                .child(empty),
        )
        .child(view().w(relative(1.0)).child(add_button));

    wrap_group_field(field, view().w(relative(1.0)).min_w(px(0.)).child(group), host)
}
