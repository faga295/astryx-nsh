use super::DataRow;
use crate::components::{
    field::effective_rtl,
    interaction::{self, FocusRingTone},
    utility_support::dev_warn,
};
use nsh_core::{
    element::{JsHost, JsIn, JsKind, JsOwned, PropError, TsTypes, View},
    geometry::Bounds,
    keymap::Keystroke,
    prelude::*,
};
use std::collections::{HashMap, HashSet};

/// The accessibility pattern a `Table` element exposes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TableAccessibilityMode {
    #[default]
    Default,
    Grid,
    #[prop(rename = "treeGrid")]
    TreeGrid,
}

/// An accessibility module passed to `Table`'s `accessibility` prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableAccessibilityModule {
    Grid,
    TreeGrid,
}

impl TableAccessibilityModule {
    pub fn mode(self) -> TableAccessibilityMode {
        match self {
            Self::Grid => TableAccessibilityMode::Grid,
            Self::TreeGrid => TableAccessibilityMode::TreeGrid,
        }
    }

    pub(super) fn mode_name(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::TreeGrid => "treeGrid",
        }
    }
}

impl JsValue for TableAccessibilityModule {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("TableAccessibilityModule", |_| {
            "export interface TableAccessibilityModule { readonly mode: \"grid\" | \"treeGrid\"; readonly plugin: () => unknown; }".into()
        })
    }

    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.kind() != JsKind::Object {
            return Err(v.expected("a table accessibility module ({ mode, plugin })"));
        }
        let mode = v.field("mode")?.get().as_string();
        let plugin_kind = v.field("plugin")?.get().kind();
        if plugin_kind != JsKind::Function {
            return Err(v.expected("a table accessibility module with a plugin function"));
        }
        match mode.as_deref() {
            Some("grid") => Ok(Self::Grid),
            Some("treeGrid") => Ok(Self::TreeGrid),
            _ => Err(v.expected("a table accessibility module with mode \"grid\" or \"treeGrid\"")),
        }
    }

    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let obj = JsOwned::new(h, h.new_object()?);
        let mode = match self {
            Self::Grid => "grid",
            Self::TreeGrid => "treeGrid",
        };
        h.set_field(
            obj.get().raw(),
            "mode",
            SharedString::from(mode).to_js(h)?.into_raw(),
        )?;
        Ok(obj)
    }
}

/// Built-in grid accessibility module for flat, unwindowed data tables with unique keys.
pub const TABLE_ACCESSIBILITY_GRID: TableAccessibilityModule = TableAccessibilityModule::Grid;

/// Return the grid accessibility module for flat, unwindowed data tables with unique keys.
pub fn table_accessibility_grid() -> TableAccessibilityModule {
    TableAccessibilityModule::Grid
}

pub(super) fn has_unique_valid_keys(rows: &[DataRow]) -> bool {
    let mut seen = HashSet::with_capacity(rows.len());
    rows.iter()
        .all(|row| row.valid_id && seen.insert(row.id.as_str()))
}

pub(super) fn describe_inertness(
    module: TableAccessibilityModule,
    row_model: &str,
    has_id_key: bool,
    is_row_windowed: bool,
    has_caller_role: bool,
) -> String {
    if module == TableAccessibilityModule::TreeGrid {
        return "no plugin gives the tree facts a tree grid needs".to_owned();
    }
    if has_caller_role {
        return "the Table has a caller role".to_owned();
    }
    if row_model != "flat" {
        return format!("the \"{row_model}\" row model is not flat");
    }
    if is_row_windowed {
        return "row windowing is on".to_owned();
    }
    if !has_id_key {
        "the Table has no explicit idKey".to_owned()
    } else {
        "a row has no unique valid key".to_owned()
    }
}

#[derive(Clone, Copy)]
pub(super) struct AccessibilityDiagnostics {
    emitted: Signal<HashSet<String>>,
}

impl AccessibilityDiagnostics {
    pub(super) fn new() -> Self {
        Self {
            emitted: signal(HashSet::new()),
        }
    }

    pub(super) fn warn_once(self, message: String) {
        if message.is_empty() {
            return;
        }
        let should_emit = self.emitted.with_untracked(|seen| !seen.contains(&message));
        if should_emit {
            self.emitted.update(|seen| {
                seen.insert(message.clone());
            });
            dev_warn("Table", &message);
        }
    }
}

fn grid_row_key_capture() -> KeyCapture {
    KeyCapture::keys(
        [
            "arrowup",
            "arrowdown",
            "arrowleft",
            "arrowright",
            "home",
            "end",
            "ctrl+home",
            "ctrl+end",
            "pageup",
            "pagedown",
        ]
        .map(|key| Keystroke::parse_with(key, false).expect("valid grid navigation key")),
    )
}

/// Roving-focus and keyboard-navigation controller for one grid-mode `Table`.
#[derive(Clone, Copy)]
pub(super) struct GridController {
    order: Signal<Vec<String>>,
    refs: Signal<HashMap<String, ElementRef>>,
    controls: Signal<HashMap<String, Vec<ElementRef>>>,
    stop_key: Signal<Option<String>>,
    stop_position: Signal<usize>,
    viewport_height: Signal<f32>,
    row_height: Signal<f32>,
}

impl GridController {
    pub(super) fn new() -> Self {
        Self {
            order: signal(Vec::new()),
            refs: signal(HashMap::new()),
            controls: signal(HashMap::new()),
            stop_key: signal(None),
            stop_position: signal(0),
            viewport_height: signal(0.),
            row_height: signal(0.),
        }
    }

    pub(super) fn reset(self) {
        self.order.set(Vec::new());
        self.refs.set(HashMap::new());
        self.controls.set(HashMap::new());
        self.stop_key.set(None);
        self.stop_position.set(0);
    }

    pub(super) fn sync_order(self, keys: Vec<String>) {
        let same = self.order.with_untracked(|current| current == &keys);
        if !same {
            self.order.set(keys);
        }
    }

    pub(super) fn note_viewport_height(self, height: f32) {
        if height.is_finite() && height > 0. {
            self.viewport_height.set(height);
        }
    }

    fn note_row_height(self, height: f32) {
        if height.is_finite() && height > 0. {
            self.row_height.set(height);
        }
    }

    fn page_size(self, fallback_len: usize) -> usize {
        let vp = self.viewport_height.get_untracked();
        let rh = self.row_height.get_untracked();
        if vp > 0. && rh > 0. {
            ((vp / rh).floor() as usize).max(1)
        } else {
            fallback_len.clamp(1, 10)
        }
    }

    fn effective_stop_key(self) -> Option<String> {
        self.order.with(|order| {
            if order.is_empty() {
                return None;
            }
            if let Some(current) = self.stop_key.get()
                && order.iter().any(|k| k == &current)
            {
                return Some(current);
            }
            let fallback = self.stop_position.get().min(order.len() - 1);
            Some(order[fallback].clone())
        })
    }

    pub(super) fn is_stop(self, key: &str) -> bool {
        self.effective_stop_key().as_deref() == Some(key)
    }

    fn set_stop(self, key: &str) {
        let pos = self
            .order
            .with_untracked(|order| order.iter().position(|k| k == key));
        if let Some(index) = pos {
            self.stop_position.set(index);
        }
        self.stop_key.set(Some(key.to_owned()));
    }

    fn focus_row_node(self, key: &str, node: ElementRef) {
        self.set_stop(key);
        node.focus();
        after_answer(move || node.focus());
    }

    fn move_to(self, index: usize) {
        let target = self.order.with_untracked(|order| {
            if order.is_empty() {
                return None;
            }
            let clamped = index.min(order.len() - 1);
            let key = order[clamped].clone();
            let node = self.refs.with_untracked(|refs| refs.get(&key).copied())?;
            Some((key, clamped, node))
        });
        if let Some((key, clamped, node)) = target {
            self.stop_position.set(clamped);
            self.stop_key.set(Some(key));
            node.focus();
            after_answer(move || node.focus());
        }
    }

    fn focus_control(self, row_key: &str, index: usize) -> bool {
        let target = self
            .controls
            .with_untracked(|map| map.get(row_key).and_then(|list| list.get(index).copied()));
        if let Some(node) = target {
            node.focus();
            true
        } else {
            false
        }
    }

    fn control_count(self, row_key: &str) -> usize {
        self.controls
            .with_untracked(|map| map.get(row_key).map_or(0, Vec::len))
    }

    pub(super) fn attach_row(self, body: View, key: String) -> View {
        let row_ref = element_ref();
        let key_for_stop = key.clone();
        let key_for_focus = key.clone();
        let key_for_keys = key.clone();
        let key_for_cleanup = key.clone();
        let self_focused = signal(false);
        let focus_within = signal(false);
        let active_control = signal(None::<usize>);

        self.refs.update(|refs| {
            refs.insert(key.clone(), row_ref);
        });
        row_ref.on_focus_in(move || {
            focus_within.set(true);
        });
        row_ref.on_focus_out(move || {
            focus_within.set(false);
            active_control.set(None);
        });
        cleanup(move || {
            let was_focused =
                self_focused.try_get().unwrap_or(false) || focus_within.try_get().unwrap_or(false);
            if let Some(mut refs) = self.refs.try_get() {
                if refs.get(&key_for_cleanup) == Some(&row_ref) {
                    refs.remove(&key_for_cleanup);
                    let _ = self.refs.try_set(refs);
                }
            }
            if let Some(mut controls) = self.controls.try_get() {
                controls.remove(&key_for_cleanup);
                let _ = self.controls.try_set(controls);
            }
            if self
                .stop_key
                .try_get()
                .flatten()
                .as_deref()
                == Some(key_for_cleanup.as_str())
            {
                let repair = self.order.try_get().and_then(|order| {
                    if order.is_empty() {
                        return None;
                    }
                    let pos = self.stop_position.try_get().unwrap_or(0);
                    let next_key = order[pos.min(order.len() - 1)].clone();
                    let node = self
                        .refs
                        .try_get()
                        .and_then(|refs| refs.get(&next_key).copied());
                    Some((next_key, node))
                });
                if let Some((next_key, node)) = repair {
                    let _ = self.stop_key.try_set(Some(next_key));
                    if was_focused && let Some(node) = node {
                        after_answer(move || node.focus());
                    }
                } else {
                    let _ = self.stop_key.try_set(None);
                }
            }
        });

        body.element_ref(&row_ref)
            .focusable(move || self.is_stop(&key_for_stop))
            .focus_visible(|fs| {
                interaction::focus_ring_style(fs, FocusRingTone::Accent)
                    .outline_offset(px(-interaction::FOCUS_RING_WIDTH))
            })
            .on_layout(move |bounds: &Bounds<Points>| {
                self.note_row_height(bounds.size.height.0);
            })
            .on_focus(move || {
                self_focused.set(true);
                active_control.set(None);
                self.set_stop(&key_for_focus);
            })
            .on_blur(move || {
                self_focused.set(false);
            })
            .capture_keys(move || {
                if self_focused.get() {
                    grid_row_key_capture()
                } else {
                    KeyCapture::None
                }
            })
            .on_key_down(move |event: &KeyEvent| {
                let key = event.key.as_ref();
                // Enter and Space on a row always pass through to the row's other handlers.
                if matches!(key, "Enter" | " ") {
                    return;
                }
                if event.modifiers.alt
                    || event.modifiers.cmd
                    || event.modifiers.shift
                    || (event.modifiers.ctrl && !matches!(key, "Home" | "End"))
                {
                    return;
                }
                let rtl = effective_rtl();
                let inline_end = if rtl { "ArrowLeft" } else { "ArrowRight" };
                let inline_start = if rtl { "ArrowRight" } else { "ArrowLeft" };

                if self_focused.get_untracked() {
                    let (index, len) = self.order.with_untracked(|order| {
                        (
                            order.iter().position(|k| k == &key_for_keys),
                            order.len(),
                        )
                    });
                    let Some(index) = index else {
                        return;
                    };
                    match key {
                        "ArrowDown" => self.move_to(index + 1),
                        "ArrowUp" => self.move_to(index.saturating_sub(1)),
                        "Home" => self.move_to(0),
                        "End" => self.move_to(len.saturating_sub(1)),
                        "PageDown" => {
                            let step = self.page_size(len);
                            self.move_to(index.saturating_add(step));
                        }
                        "PageUp" => {
                            let step = self.page_size(len);
                            self.move_to(index.saturating_sub(step));
                        }
                        k if k == inline_end => {
                            if self.focus_control(&key_for_keys, 0) {
                                active_control.set(Some(0));
                            }
                        }
                        _ => {}
                    }
                } else if focus_within.get_untracked() {
                    match key {
                        "Escape" => {
                            active_control.set(None);
                            self.focus_row_node(&key_for_keys, row_ref);
                        }
                        k if k == inline_start => {
                            if let Some(current) = active_control.get_untracked() {
                                if current > 0 && self.focus_control(&key_for_keys, current - 1) {
                                    active_control.set(Some(current - 1));
                                } else {
                                    active_control.set(None);
                                    self.focus_row_node(&key_for_keys, row_ref);
                                }
                            }
                        }
                        k if k == inline_end => {
                            if let Some(current) = active_control.get_untracked() {
                                let next = current + 1;
                                if next < self.control_count(&key_for_keys)
                                    && self.focus_control(&key_for_keys, next)
                                {
                                    active_control.set(Some(next));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            })
    }
}
