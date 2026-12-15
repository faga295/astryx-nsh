//! `createReorderable`: a standalone reorderable collection controller.
//!
//! NSH's `List` renders application-owned rows. This controller carries the
//! reorder session those rows use: pointer-drag preview/commit/cancel,
//! keyboard reorder mode with arrow moves and Escape, accessibility live
//! announcements, boundary rules from `isReorderable`, and handle placement
//! options. Pass the ordered keys (`keys` or `setKeys`) and render the rows
//! from `preview()` or your own state updated in `onReorder`.

use super::callback::SyncCallbackProp;
use super::utility_support::{call_sync, dev_warn};
use nsh_core::element::{JsHost, JsIn, JsOwned, JsObject, JsValue, PropError, PropEnum, TsTypes};
use nsh_core::element::announce_for_accessibility;
use nsh_core::prelude::*;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// A stable row key: a string or a number.
#[derive(Debug, Clone, PartialEq)]
pub enum ReorderKey {
    /// A string key.
    String(SharedString),
    /// A numeric key.
    Number(f64),
}

impl From<&str> for ReorderKey {
    fn from(value: &str) -> Self {
        Self::String(SharedString::from(value.to_owned()))
    }
}

impl From<String> for ReorderKey {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}

impl From<f64> for ReorderKey {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i32> for ReorderKey {
    fn from(value: i32) -> Self {
        Self::Number(value as f64)
    }
}

impl fmt::Display for ReorderKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => f.write_str(value),
            Self::Number(value) => {
                if value.is_finite() && value.fract() == 0.0 {
                    write!(f, "{}", *value as i64)
                } else {
                    write!(f, "{value}")
                }
            }
        }
    }
}

impl JsValue for ReorderKey {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("ReorderKey", |_| {
            "/** A stable row key: a string or a number. */\nexport type ReorderKey = string | number;"
                .into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() == nsh_core::element::JsKind::Number {
            f64::from_js(value).map(Self::Number)
        } else {
            SharedString::from_js(value).map(Self::String)
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::String(value) => value.to_js(host),
            Self::Number(value) => value.to_js(host),
        }
    }
}

/// A committed move: the item that moved and where it went.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ReorderMove {
    /// The moved item's key.
    pub key: ReorderKey,
    /// Its index after the move in the full order of the collection's items.
    pub to: i64,
}

/// The edge of each item that the handle sits at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReorderPlacement {
    /// Before the item's content.
    Start,
    /// After the item's content.
    #[default]
    End,
}

/// How the handle reveals itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReorderRevealBehavior {
    /// It takes its own place in its item and always shows.
    #[default]
    Always,
    /// It shows while hovered or focused on fine pointers, and always on
    /// coarse pointers.
    Adaptive,
}

/// Where each item's reorder handle sits and when it shows.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ReorderHandleOptions {
    /// The edge of each item that the handle sits at. Defaults to `'end'`.
    pub placement: Option<ReorderPlacement>,
    /// How the handle reveals itself. Defaults to `'always'`.
    pub reveal_behavior: Option<ReorderRevealBehavior>,
}

/// Options of `createReorderable`.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ReorderableOptions {
    /// Called once per committed move with the moved item's key and its index
    /// after the move. Apply it by rendering the items in their new order. A
    /// cancelled drag calls nothing.
    pub on_reorder: SyncCallbackProp<ReorderMove>,
    /// Whether the item with `key` can move. An item it rejects shows no
    /// handle and cannot be picked up; one at either end also bounds the
    /// others.
    pub is_reorderable: Option<SyncCallbackProp<ReorderKey, bool>>,
    /// Where each item's handle sits and when it shows.
    pub handle: Option<ReorderHandleOptions>,
    /// Initial item keys in display order. Update them with `setKeys` when the
    /// application's order changes outside the controller.
    pub keys: Option<Vec<ReorderKey>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReorderMode {
    Drag,
    Keyboard,
}

struct Active {
    key: ReorderKey,
    original_index: usize,
    current_index: usize,
    mode: ReorderMode,
    original_order: Vec<ReorderKey>,
    preview: Vec<ReorderKey>,
}

struct ReorderState {
    keys: Vec<ReorderKey>,
    active: Option<Active>,
    status: SharedString,
    destroyed: bool,
}

/// A collection's reorder controller, made by `createReorderable`.
#[class]
#[derive(Clone)]
pub struct Reorderable {
    on_reorder: SyncCallbackProp<ReorderMove>,
    is_reorderable: Option<SyncCallbackProp<ReorderKey, bool>>,
    placement: ReorderPlacement,
    reveal_behavior: ReorderRevealBehavior,
    state: Rc<RefCell<ReorderState>>,
}

fn runtime_active() -> bool {
    nsh_core::element::engine_id().is_some()
}

fn describe_position(key: &ReorderKey, index: usize, len: usize) -> String {
    format!("{key}, position {} of {len}", index + 1)
}

fn describe_move(order: &[ReorderKey], index: usize) -> String {
    let len = order.len();
    let key = &order[index];
    let mut text = describe_position(key, index, len);
    if index > 0 {
        text.push_str(&format!(", after {}", order[index - 1]));
    }
    if index + 1 < len {
        text.push_str(&format!(", before {}", order[index + 1]));
    }
    text
}

impl Reorderable {
    fn allowed_flags(&self, keys: &[ReorderKey]) -> Vec<bool> {
        keys.iter()
            .map(|key| {
                self.is_reorderable
                    .as_ref()
                    .map_or(true, |predicate| {
                        call_sync(predicate, key.clone()).unwrap_or(true)
                    })
            })
            .collect()
    }

    fn is_key_allowed(&self, key: &ReorderKey) -> bool {
        self.is_reorderable
            .as_ref()
            .map_or(true, |predicate| {
                call_sync(predicate, key.clone()).unwrap_or(true)
            })
    }

    fn bounds_for(flags: &[bool], index: usize) -> (usize, usize) {
        let len = flags.len();
        let mut low = 0;
        while low < index && !flags.get(low).copied().unwrap_or(false) {
            low += 1;
        }
        let mut high = len.saturating_sub(1);
        while high > index && !flags.get(high).copied().unwrap_or(false) {
            high = high.saturating_sub(1);
        }
        (low.min(high), high)
    }

    fn set_status_and_announce(&self, message: String, announce: bool) {
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.status = message.clone().into();
        }
        if announce && !message.is_empty() && runtime_active() {
            announce_for_accessibility(message);
        }
    }

    fn report_reorder(&self, key: ReorderKey, to: usize) {
        let callback = self.on_reorder.clone();
        if let Err(error) = call_sync(
            &callback,
            ReorderMove {
                key,
                to: to as i64,
            },
        ) {
            dev_warn("createReorderable", &error);
        }
    }

    fn forbid_message(&self, key: &ReorderKey, len: usize, index: usize) -> String {
        format!("{key}, cannot move from position {} of {len}", index + 1)
    }
}

#[class]
impl Reorderable {
    /// Synchronizes the ordered item keys (for example after the application
    /// changed its list outside this controller).
    pub fn set_keys(&self, keys: Vec<ReorderKey>) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.keys = keys;
        let keys_snapshot = state.keys.clone();
        if let Some(active) = state.active.as_mut() {
            if let Some(index) = keys_snapshot.iter().position(|key| key == &active.key) {
                active.original_index = index;
                active.current_index = index;
                active.original_order = keys_snapshot.clone();
                active.preview = keys_snapshot;
            } else {
                state.active = None;
            }
        }
    }

    /// Enters reorder mode for the item with `key` from the application's own
    /// UI, as activating its handle does. A key that cannot move or is not
    /// present does nothing and warns in development.
    pub fn start(&self, key: ReorderKey) {
        let (index, keys, destroyed) = {
            let state = self.state.borrow();
            (
                state.keys.iter().position(|candidate| candidate == &key),
                state.keys.clone(),
                state.destroyed,
            )
        };
        if destroyed {
            return;
        }
        let Some(index) = index else {
            dev_warn(
                "createReorderable",
                &format!("start({key}): the key is not in the collection."),
            );
            return;
        };
        if !self.is_key_allowed(&key) {
            let message = format!("{key}, cannot be moved");
            self.set_status_and_announce(message, true);
            return;
        }
        let message = format!(
            "{key}, position {} of {}. Use Up and Down arrow keys to move, and Escape to finish.",
            index + 1,
            keys.len()
        );
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.active = Some(Active {
                key,
                original_index: index,
                current_index: index,
                mode: ReorderMode::Keyboard,
                original_order: state.keys.clone(),
                preview: state.keys.clone(),
            });
            state.status = message.clone().into();
        }
        if runtime_active() {
            announce_for_accessibility(message);
        }
    }

    /// Starts or ends reorder mode for `key` (the handle's activation).
    pub fn toggle(&self, key: ReorderKey) {
        let active = {
            let state = self.state.borrow();
            matches!(
                &state.active,
                Some(active)
                    if active.key == key && active.mode == ReorderMode::Keyboard
            )
        };
        if active {
            self.end();
        } else {
            self.start(key);
        }
    }

    /// Begins a pointer drag for the item with `key`.
    pub fn begin_drag(&self, key: ReorderKey) {
        let (index, keys, destroyed) = {
            let state = self.state.borrow();
            (
                state.keys.iter().position(|candidate| candidate == &key),
                state.keys.clone(),
                state.destroyed,
            )
        };
        if destroyed {
            return;
        }
        let Some(index) = index else {
            dev_warn(
                "createReorderable",
                &format!("beginDrag({key}): the key is not in the collection."),
            );
            return;
        };
        if !self.is_key_allowed(&key) {
            return;
        }
        if self.state.borrow().destroyed {
            return;
        }
        let message = format!(
            "Picked up {key}, position {} of {}",
            index + 1,
            keys.len()
        );
        {
            let mut state = self.state.borrow_mut();
            if state.destroyed {
                return;
            }
            state.active = Some(Active {
                key,
                original_index: index,
                current_index: index,
                mode: ReorderMode::Drag,
                original_order: state.keys.clone(),
                preview: state.keys.clone(),
            });
            state.status = message.clone().into();
        }
        if runtime_active() {
            announce_for_accessibility(message);
        }
    }

    /// Moves the dragged item's preview to `index`, clamped to the allowed
    /// bounds between non-reorderable items.
    pub fn drag_to(&self, index: i32) {
        let (key, current, keys, original_index, mode, active_current) = {
            let state = self.state.borrow();
            let Some(active) = &state.active else {
                return;
            };
            (
                active.key.clone(),
                active.current_index,
                state.keys.clone(),
                active.original_index,
                active.mode,
                active.current_index,
            )
        };
        let _ = (key, current);
        if mode != ReorderMode::Drag {
            return;
        }
        let flags = self.allowed_flags(&keys);
        let (low, high) = Self::bounds_for(&flags, original_index);
        let target = index.clamp(low as i32, high as i32).max(0) as usize;
        let target = target.min(keys.len().saturating_sub(1));
        if target == active_current {
            return;
        }
        let (preview, message) = {
            let mut state = self.state.borrow_mut();
            let Some(active) = &mut state.active else {
                return;
            };
            let mut preview = active.original_order.clone();
            if let Some(from) = preview.iter().position(|candidate| candidate == &active.key) {
                let moved = preview.remove(from);
                let to = target.min(preview.len());
                preview.insert(to, moved);
            }
            active.current_index = target;
            active.preview = preview.clone();
            let message = describe_move(&preview, target);
            state.status = message.clone().into();
            (preview, message)
        };
        let _ = preview;
        if runtime_active() {
            announce_for_accessibility(message);
        }
    }

    /// Moves the dragged item's preview by `delta` rows.
    pub fn drag_by(&self, delta: i32) {
        let current = {
            let state = self.state.borrow();
            state.active.as_ref().map_or(0, |active| active.current_index)
        };
        self.drag_to((current as i32).saturating_add(delta));
    }

    /// Drops the dragged item (or commits the keyboard session), reporting
    /// the move once when it changed.
    pub fn drop(&self) {
        let (key, from, to, mode, preview, len) = {
            let state = self.state.borrow();
            let Some(active) = &state.active else {
                return;
            };
            (
                active.key.clone(),
                active.original_index,
                active.current_index,
                active.mode,
                active.preview.clone(),
                state.keys.len(),
            )
        };
        if mode == ReorderMode::Keyboard {
            self.end();
            return;
        }
        if from == to {
            {
                let mut state = self.state.borrow_mut();
                state.active = None;
                let message = format!(
                    "{key}, returned to {}",
                    describe_position(&key, from, len)
                );
                state.status = message.clone().into();
            }
            return;
        }
        let message = describe_move(&preview, to);
        {
            let mut state = self.state.borrow_mut();
            state.keys = preview;
            state.active = None;
            state.status = message.clone().into();
        }
        if runtime_active() {
            announce_for_accessibility(message);
        }
        self.report_reorder(key, to);
    }

    /// Ends reorder mode, keeping the moves already reported.
    pub fn end(&self) {
        let (key, index, len) = {
            let state = self.state.borrow();
            let Some(active) = &state.active else {
                return;
            };
            (
                active.key.clone(),
                active.current_index,
                state.keys.len(),
            )
        };
        let message = format!(
            "{key}, reorder mode ended at {}",
            describe_position(&key, index, len)
        );
        {
            let mut state = self.state.borrow_mut();
            state.active = None;
            state.status = message.clone().into();
        }
        if runtime_active() {
            announce_for_accessibility(message);
        }
    }

    /// Cancels a drag (restoring its original order and calling no
    /// `onReorder`) or ends keyboard reorder mode keeping its moves.
    pub fn cancel(&self) {
        let mode = {
            let state = self.state.borrow();
            state.active.as_ref().map(|active| active.mode)
        };
        match mode {
            Some(ReorderMode::Drag) => {
                let (key, index, len) = {
                    let state = self.state.borrow();
                    let Some(active) = &state.active else {
                        return;
                    };
                    (
                        active.key.clone(),
                        active.original_index,
                        state.keys.len(),
                    )
                };
                let message = format!(
                    "{key}, move cancelled, at {}",
                    describe_position(&key, index, len)
                );
                {
                    let mut state = self.state.borrow_mut();
                    state.active = None;
                    state.status = message.clone().into();
                }
                if runtime_active() {
                    announce_for_accessibility(message);
                }
            }
            Some(ReorderMode::Keyboard) => self.end(),
            None => {}
        }
    }

    /// Commits the active drag or ends keyboard mode (alias of `drop`/`end`).
    pub fn commit(&self) {
        let mode = {
            let state = self.state.borrow();
            state.active.as_ref().map(|active| active.mode)
        };
        match mode {
            Some(ReorderMode::Drag) => self.drop(),
            Some(ReorderMode::Keyboard) => self.end(),
            None => {}
        }
    }

    /// Moves the active keyboard item by `delta` positions (normally -1 or
    /// +1). A move into or past a non-reorderable item is refused and
    /// announced.
    pub fn move_by(&self, delta: i32) {
        if delta == 0 {
            return;
        }
        let (key, current, keys, mode) = {
            let state = self.state.borrow();
            let Some(active) = &state.active else {
                return;
            };
            (
                active.key.clone(),
                active.current_index,
                state.keys.clone(),
                active.mode,
            )
        };
        if mode != ReorderMode::Keyboard {
            return;
        }
        let len = keys.len();
        let flags = self.allowed_flags(&keys);
        let Some(current_index) = keys.iter().position(|candidate| candidate == &key) else {
            return;
        };
        let (low, high) = Self::bounds_for(&flags, current_index);
        let raw_target = (current_index as i32).saturating_add(delta);
        let target = raw_target.clamp(low as i32, high as i32).max(0) as usize;
        let target = target.min(len.saturating_sub(1));
        if target == current_index {
            let blocker = if delta < 0 {
                low.checked_sub(1).and_then(|i| keys.get(i))
            } else {
                flags
                    .iter()
                    .enumerate()
                    .skip(current_index + 1)
                    .find(|(_, allowed)| !**allowed)
                    .and_then(|(i, _)| keys.get(i))
            };
            let message = if let Some(blocker) = blocker {
                format!("{key}, cannot move past {blocker}")
            } else {
                self.forbid_message(&key, len, current_index)
            };
            self.set_status_and_announce(message, true);
            return;
        }
        let (message, target) = {
            let mut state = self.state.borrow_mut();
            {
                let Some(active) = state.active.as_ref() else {
                    return;
                };
                if state.destroyed
                    || active.mode != ReorderMode::Keyboard
                    || state.keys.len() != flags.len()
                {
                    return;
                }
            }
            let Some(current_index) = state.keys.iter().position(|candidate| candidate == &key) else {
                return;
            };
            let target = (current_index as i32)
                .saturating_add(delta)
                .clamp(low as i32, high as i32)
                .max(0) as usize;
            let target = target.min(state.keys.len().saturating_sub(1));
            if target == current_index {
                return;
            }
            let moved = state.keys.remove(current_index);
            state.keys.insert(target, moved);
            if let Some(active) = state.active.as_mut() {
                active.current_index = target;
            }
            let message = describe_move(&state.keys, target);
            state.status = message.clone().into();
            (message, target)
        };
        let _ = current;
        if runtime_active() {
            announce_for_accessibility(message);
        }
        self.report_reorder(key, target);
    }

    /// Moves the active keyboard item one position up.
    pub fn move_up(&self) {
        self.move_by(-1);
    }

    /// Moves the active keyboard item one position down.
    pub fn move_down(&self) {
        self.move_by(1);
    }

    /// The current item keys, in order.
    #[getter]
    pub fn keys(&self) -> Vec<ReorderKey> {
        self.state.borrow().keys.clone()
    }

    /// The item keys as rendered during a drag: the preview order when a drag
    /// is in progress, otherwise `keys`.
    #[getter]
    pub fn preview(&self) -> Vec<ReorderKey> {
        let state = self.state.borrow();
        if let Some(active) = &state.active
            && active.mode == ReorderMode::Drag
        {
            return active.preview.clone();
        }
        state.keys.clone()
    }

    /// Whether a reorder session (drag or keyboard mode) is active.
    #[getter]
    pub fn is_active(&self) -> bool {
        self.state.borrow().active.is_some()
    }

    /// Whether a pointer drag is in progress.
    #[getter]
    pub fn is_dragging(&self) -> bool {
        self.state
            .borrow()
            .active
            .as_ref()
            .is_some_and(|active| active.mode == ReorderMode::Drag)
    }

    /// Whether keyboard reorder mode is active.
    #[getter]
    pub fn is_keyboard_mode(&self) -> bool {
        self.state
            .borrow()
            .active
            .as_ref()
            .is_some_and(|active| active.mode == ReorderMode::Keyboard)
    }

    /// The active item's key, or null.
    #[getter]
    pub fn active_key(&self) -> Option<ReorderKey> {
        self.state
            .borrow()
            .active
            .as_ref()
            .map(|active| active.key.clone())
    }

    /// The active item's current index, or -1 when idle.
    #[getter]
    pub fn active_index(&self) -> i32 {
        self.state
            .borrow()
            .active
            .as_ref()
            .map_or(-1, |active| active.current_index as i32)
    }

    /// The latest reorder status or live announcement text.
    #[getter]
    pub fn status(&self) -> SharedString {
        self.state.borrow().status.clone()
    }

    /// The resolved handle placement (`'end'` by default).
    #[getter]
    pub fn handle_placement(&self) -> ReorderPlacement {
        self.placement
    }

    /// The resolved handle reveal behavior (`'always'` by default).
    #[getter]
    pub fn handle_reveal_behavior(&self) -> ReorderRevealBehavior {
        self.reveal_behavior
    }

    /// Ends any active session without reporting and releases the controller.
    pub fn destroy(&self) {
        let mut state = self.state.borrow_mut();
        if state.destroyed {
            return;
        }
        state.destroyed = true;
        state.active = None;
    }
}

impl Reorderable {
    /// Build a drag session for a key that is already known to exist; useful
    /// for Rust callers.
    pub fn begin_drag_rust(&self, key: impl Into<ReorderKey>) {
        self.begin_drag(key.into());
    }

    /// Start keyboard reorder mode for a string key.
    pub fn start_key(&self, key: &str) {
        self.start(ReorderKey::from(key));
    }
}

/// Makes a collection's rows reorderable: pass an options object with
/// `onReorder`, optional `isReorderable` and optional `handle` options. The
/// returned controller carries the drag/keyboard session, announcements and
/// `start(key)` entry point.
pub fn create_reorderable(options: ReorderableOptions) -> Reorderable {
    let placement = options
        .handle
        .as_ref()
        .and_then(|handle| handle.placement)
        .unwrap_or_default();
    let reveal_behavior = options
        .handle
        .as_ref()
        .and_then(|handle| handle.reveal_behavior)
        .unwrap_or_default();
    let keys = options.keys.unwrap_or_default();
    Reorderable {
        on_reorder: options.on_reorder,
        is_reorderable: options.is_reorderable,
        placement,
        reveal_behavior,
        state: Rc::new(RefCell::new(ReorderState {
            keys,
            active: None,
            status: SharedString::new_static(""),
            destroyed: false,
        })),
    }
}

#[module]
pub struct ReorderableFunctions;

#[module(flat)]
impl ReorderableFunctions {
    /// Create a collection's reorder controller with drag and keyboard reorder
    /// modes, live announcements and cancel/commit transitions.
    pub fn create_reorderable(options: ReorderableOptions) -> Reorderable {
        create_reorderable(options)
    }
}
