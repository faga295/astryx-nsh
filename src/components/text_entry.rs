//! Native single- and multiline text editing, including IME composition.
use super::{
    action_lifecycle::{Cancellation, OptimisticAction},
    field::{
        FieldLabelIds, FieldParts, accent_muted, body_input_font_size, control_foreground,
        control_surface, effective_rtl, field_props, hover_inset_ring_color, inline_row,
        input_clear_button, input_group_item_class, local, secondary_icon_slot, tip,
    },
};
use crate::{CallbackProp, FieldSize, NodeContent, SyncCallbackProp, theme};
use nsh_core::{
    AutoCapitalize, AutoFill, KeyboardType, PasteBehavior, PasteEvent, PointerEvents,
    ReturnKeyType, SubmitBehavior,
    element::{
        Arg, Class, Instance, JsHost, JsIn, JsOwned, JsValue, PropError, Ret, Settles, TsTypes,
        input, spawn,
    },
    prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum TextInputType {
    #[default]
    Text,
    Password,
    Email,
    Search,
    Tel,
    Url,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum EntryInputMode {
    None,
    Text,
    Tel,
    Url,
    Email,
    Numeric,
    Decimal,
    Search,
}
/// Labels accepted by HTML enterkeyhint, translated to the NSH return key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum EnterKeyHint {
    Enter,
    Done,
    Go,
    Next,
    Previous,
    Search,
    #[default]
    Send,
}
impl EnterKeyHint {
    pub(super) fn native(self) -> ReturnKeyType {
        match self {
            Self::Enter | Self::Previous => ReturnKeyType::Default,
            Self::Done => ReturnKeyType::Done,
            Self::Go => ReturnKeyType::Go,
            Self::Next => ReturnKeyType::Next,
            Self::Search => ReturnKeyType::Search,
            Self::Send => ReturnKeyType::Send,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum EntryCapitalize {
    None,
    Off,
    On,
    Sentences,
    Words,
    Characters,
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TextEntryTarget {
    pub name: SharedString,
    pub value: SharedString,
}

/// One file supplied with a native paste. Unread, oversized files have empty bytes.
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct TextEntryPasteFile {
    pub name: SharedString,
    pub r#type: SharedString,
    pub size: u64,
    pub bytes: Vec<u8>,
}

impl From<&nsh_core::PastedFile> for TextEntryPasteFile {
    fn from(file: &nsh_core::PastedFile) -> Self {
        Self {
            name: file.name.clone().into(),
            r#type: file.mime.clone().into(),
            size: file.len,
            bytes: file.data.clone(),
        }
    }
}

mod events {
    use super::*;

    #[class]
    pub struct TextClipboardData(pub PasteEvent);

    #[class]
    impl TextClipboardData {
        pub fn get_data(&self, format: String) -> SharedString {
            match format.to_ascii_lowercase().as_str() {
                "text/plain" | "text" => self.0.text.clone(),
                "text/html" => self.0.html.clone(),
                "text/uri-list" => self.0.uris.join("\r\n"),
                _ => String::new(),
            }
            .into()
        }
        #[getter]
        pub fn files(&self) -> Vec<TextEntryPasteFile> {
            self.0.files.iter().map(Into::into).collect()
        }
        #[getter]
        pub fn too_large(&self) -> Vec<TextEntryPasteFile> {
            self.0.too_large.iter().map(Into::into).collect()
        }
        #[getter]
        pub fn uris(&self) -> Vec<String> {
            self.0.uris.clone()
        }
    }
    #[class]
    pub struct TextEntryEvent {
        pub target: TextEntryTarget,
        pub keyboard: Option<KeyEvent>,
        pub composing: bool,
        pub clipboard: Option<Instance<TextClipboardData>>,
        pub cancellation: Cancellation,
    }
    #[class]
    impl TextEntryEvent {
        #[getter]
        pub fn target(&self) -> TextEntryTarget {
            self.target.clone()
        }
        #[getter]
        pub fn current_target(&self) -> TextEntryTarget {
            self.target.clone()
        }
        #[getter]
        pub fn key(&self) -> SharedString {
            self.keyboard
                .as_ref()
                .map(|e| e.key.clone())
                .unwrap_or_default()
        }
        #[getter]
        pub fn code(&self) -> SharedString {
            self.keyboard
                .as_ref()
                .map(|e| e.code.clone())
                .unwrap_or_default()
        }
        #[getter]
        pub fn repeat(&self) -> bool {
            self.keyboard.as_ref().is_some_and(|e| e.repeat)
        }
        #[getter]
        pub fn shift_key(&self) -> bool {
            self.keyboard.as_ref().is_some_and(|e| e.modifiers.shift)
        }
        #[getter]
        pub fn ctrl_key(&self) -> bool {
            self.keyboard.as_ref().is_some_and(|e| e.modifiers.ctrl)
        }
        #[getter]
        pub fn alt_key(&self) -> bool {
            self.keyboard.as_ref().is_some_and(|e| e.modifiers.alt)
        }
        #[getter]
        pub fn meta_key(&self) -> bool {
            self.keyboard.as_ref().is_some_and(|e| e.modifiers.cmd)
        }
        #[getter]
        pub fn is_composing(&self) -> bool {
            self.composing
        }
        #[getter]
        pub fn text(&self) -> SharedString {
            self.clipboard
                .as_ref()
                .map(|c| c.with(|c| c.0.text.clone().into()))
                .unwrap_or_default()
        }
        #[getter]
        pub fn html(&self) -> SharedString {
            self.clipboard
                .as_ref()
                .map(|c| c.with(|c| c.0.html.clone().into()))
                .unwrap_or_default()
        }
        #[getter]
        pub fn clipboard_data(&self) -> Option<Instance<TextClipboardData>> {
            self.clipboard.clone()
        }
        #[getter]
        pub fn default_prevented(&self) -> bool {
            self.cancellation.is_prevented()
        }
        pub fn prevent_default(&self) {
            self.cancellation.prevent();
        }
    }
}

#[derive(Clone, Debug)]
pub struct TextEntryEvent(Instance<events::TextEntryEvent>);
impl TextEntryEvent {
    pub(crate) fn snapshot(
        name: Option<SharedString>,
        value: SharedString,
        key: Option<&KeyEvent>,
        composing: bool,
        paste: Option<&PasteEvent>,
    ) -> Self {
        Self(Instance::new(events::TextEntryEvent {
            target: TextEntryTarget {
                name: name.unwrap_or_default(),
                value,
            },
            keyboard: key.cloned(),
            composing,
            clipboard: paste
                .cloned()
                .map(|p| Instance::new(events::TextClipboardData(p))),
            cancellation: Cancellation::with_initial(key.is_some_and(|e| e.default_prevented)),
        }))
    }
    pub fn target(&self) -> TextEntryTarget {
        self.0.with(|e| e.target())
    }
    pub fn prevent_default(&self) {
        self.0.with(|e| e.prevent_default());
    }
    pub fn default_prevented(&self) -> bool {
        self.0.with(|e| e.default_prevented())
    }
    pub(crate) fn seal_callback(&self) -> Box<dyn FnOnce()> {
        let event = self.clone();
        Box::new(move || event.0.with(|e| e.cancellation.seal()))
    }
    pub(crate) fn action_prevented(&self) -> bool {
        self.0.with(|e| e.cancellation.is_action_prevented())
    }
    pub fn key(&self) -> SharedString {
        self.0.with(|e| e.key())
    }
    pub fn text(&self) -> SharedString {
        self.0.with(|e| e.text())
    }
    pub fn html(&self) -> SharedString {
        self.0.with(|e| e.html())
    }
    pub fn clipboard_data(&self) -> Option<PasteEvent> {
        self.0
            .with(|e| e.clipboard.as_ref().map(|c| c.with(|c| c.0.clone())))
    }
    pub fn keyboard_event(&self) -> Option<KeyEvent> {
        self.0.with(|e| e.keyboard.clone())
    }
    pub fn is_composing(&self) -> bool {
        self.0.with(|e| e.is_composing())
    }
}
impl PartialEq for TextEntryEvent {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}
impl JsValue for TextEntryEvent {
    fn ts_type(types: &mut TsTypes) -> String {
        super::field::declare_form_aliases(types);
        types.class(events::TextEntryEvent::DEF)
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        <Instance<events::TextEntryEvent> as Arg>::from_js(v).map(Self)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.clone().into_js(h)
    }
}
pub(crate) fn register_entry_types(r: &mut Registry) {
    r.class::<events::TextClipboardData>();
    r.class::<events::TextEntryEvent>();
}

pub type TextEntryChangeHandler = SyncCallbackProp<(SharedString, TextEntryEvent)>;
pub type TextEntryChangeAction = CallbackProp<(SharedString, TextEntryEvent), Settles>;
pub type TextEntryHandler = SyncCallbackProp<TextEntryEvent>;

#[doc(hidden)]
pub struct InheritedFieldSize;

macro_rules! field_size_handle {
    ($($handle:ident),+) => {$(
        impl nsh_core::element::IntoProp<Option<FieldSize>, InheritedFieldSize> for $handle<FieldSize> {
            fn into_prop(self) -> Reactive<Option<FieldSize>> {
                self.into_reactive().map(Some)
            }
        }
    )+};
}
field_size_handle!(Signal, ReadSignal, Memo, Prop);
impl nsh_core::element::IntoProp<Option<FieldSize>, InheritedFieldSize> for Reactive<FieldSize> {
    fn into_prop(self) -> Reactive<Option<FieldSize>> {
        self.map(Some)
    }
}

macro_rules! entry_props {
    ($name:ident { $($extra:tt)* }) => {
        field_props!($name {
            /// Controlled value displayed by the control.
            pub value: Prop<SharedString>,
            /// Prompt displayed while the value is empty.
            pub placeholder: Prop<Option<SharedString>>,
            /// Receives the proposed controlled value.
            pub on_change: Prop<Option<TextEntryChangeHandler>>,
            /// Runs after the change handler and may complete asynchronously.
            pub change_action: Prop<Option<TextEntryChangeAction>>,
            /// Receives a snapshot when the control gains focus.
            pub on_focus: Prop<Option<TextEntryHandler>>,
            /// Receives a snapshot when the control loses focus.
            pub on_blur: Prop<Option<TextEntryHandler>>,
            /// Name included in the native event target.
            pub html_name: Prop<Option<SharedString>>,
            /// Explanation available while the field is disabled.
            pub disabled_message: Prop<Option<SharedString>>,
            /// An icon name or native content at the beginning of the control.
            pub start_icon: Prop<Option<NodeContent>>,
            /// Select the control's height and padding.
            pub size: Prop<Option<FieldSize>>,
            /// Preserve focus and prevent changes to the value.
            #[prop(default)]
            pub is_read_only: Prop<bool>,
            /// Display a busy indicator.
            #[prop(default)]
            pub is_loading: Prop<bool>,
            /// Request focus when the native input mounts.
            #[prop(default)]
            pub has_auto_focus: Prop<bool>,
            /// Configure the return key on supported software keyboards.
            pub enter_key_hint: Prop<Option<EnterKeyHint>>,
            /// Hint for the native software keyboard layout.
            pub input_mode: Prop<Option<EntryInputMode>>,
            /// Configure native text capitalization.
            pub auto_capitalize: Prop<Option<EntryCapitalize>>,
            /// Configure the native correction service.
            pub has_auto_correct: Prop<Option<bool>>,
            /// Specify an autofill hint recognized by the platform.
            pub auto_complete: Prop<Option<SharedString>>,
            /// Request native spelling assistance when autocorrection is unspecified.
            pub has_spell_check: Prop<Option<bool>>,
            /// NSH utility classes applied to the control surface.
            pub control_class_name: Prop<Option<SharedString>>,
            /// Native style applied to the control surface.
            #[prop(default)]
            pub control_style: Prop<nsh_core::element::Style>,
            $($extra)*
        });
        impl $name {
            fn entry(&self) -> Entry {
                Entry {
                    field:self.field(), value:self.value, placeholder:self.placeholder,
                    change:self.on_change, action:self.change_action, focus:self.on_focus, blur:self.on_blur,
                    name:self.html_name, reason:self.disabled_message, icon:self.start_icon, size:self.size,
                    readonly:self.is_read_only, loading:self.is_loading, autofocus:self.has_auto_focus,
                    hint:self.enter_key_hint, mode:self.input_mode, capitals:self.auto_capitalize,
                    correct:self.has_auto_correct, spell:self.has_spell_check, complete:self.auto_complete, control_class:self.control_class_name,control_style:self.control_style,
                }
            }
        }
    }
}
entry_props!(TextInputProps {
    /// Choose plain, masked, search or specialized input.
    #[prop(default,rename="type")]
    pub input_type: Prop<TextInputType>,
    /// Show an action that clears a nonempty editable value.
    #[prop(default)]
    pub has_clear: Prop<bool>,
    /// Runs on single-line submission after composition finishes.
    pub on_enter: Prop<Option<SyncCallbackProp<()>>>,
    /// Receives the key and current controlled value.
    pub on_key_down: Prop<Option<TextEntryHandler>>,
});
entry_props!(TextAreaProps {
    /// Initial height in text rows.
    #[prop(default = 3)]
    pub rows: Prop<u32>,
    /// Display a soft character limit counted in grapheme clusters.
    pub max_length: Prop<Option<u32>>,
    /// Limit accepted edits by UTF-16 code units.
    pub html_max_length: Prop<Option<u32>>,
    /// Inspect plain text and HTML and optionally prevent insertion.
    pub on_paste: Prop<Option<TextEntryHandler>>,
});
#[derive(Clone, Copy)]
struct Entry {
    field: FieldParts,
    value: Prop<SharedString>,
    placeholder: Prop<Option<SharedString>>,
    change: Prop<Option<TextEntryChangeHandler>>,
    action: Prop<Option<TextEntryChangeAction>>,
    focus: Prop<Option<TextEntryHandler>>,
    blur: Prop<Option<TextEntryHandler>>,
    name: Prop<Option<SharedString>>,
    reason: Prop<Option<SharedString>>,
    icon: Prop<Option<NodeContent>>,
    size: Prop<Option<FieldSize>>,
    readonly: Prop<bool>,
    loading: Prop<bool>,
    autofocus: Prop<bool>,
    hint: Prop<Option<EnterKeyHint>>,
    mode: Prop<Option<EntryInputMode>>,
    capitals: Prop<Option<EntryCapitalize>>,
    spell: Prop<Option<bool>>,
    control_class: Prop<Option<SharedString>>,
    control_style: Prop<nsh_core::element::Style>,
    correct: Prop<Option<bool>>,
    complete: Prop<Option<SharedString>>,
}
#[derive(Clone, Copy)]
enum Editor {
    Line {
        kind: Prop<TextInputType>,
        clear: Prop<bool>,
        enter: Prop<Option<SyncCallbackProp<()>>>,
        key: Prop<Option<TextEntryHandler>>,
    },
    Area {
        rows: Prop<u32>,
        limit: Prop<Option<u32>>,
        hard_limit: Prop<Option<u32>>,
        paste: Prop<Option<TextEntryHandler>>,
    },
}
impl Editor {
    fn kind(self) -> TextInputType {
        match self {
            Self::Line { kind, .. } => kind.get(),
            Self::Area { .. } => TextInputType::Text,
        }
    }
}

// Preserve the unedited suffix of a middle insertion. HTML's hard limit
// counts UTF-16 units and permits deleting from an already oversized value.
fn limit_edit(before: &str, next: &str, limit: u32) -> String {
    let units = |s: &str| s.encode_utf16().count();
    if units(next) <= limit as usize || units(next) < units(before) {
        return next.to_owned();
    }
    let prefix = before
        .chars()
        .zip(next.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    let suffix = before[prefix..]
        .chars()
        .rev()
        .zip(next[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    let (left, tail) = next.split_at(prefix);
    let (insert, right) = tail.split_at(tail.len() - suffix);
    let mut room = (limit as usize).saturating_sub(units(left) + units(right));
    let accepted = insert
        .chars()
        .take_while(|c| {
            if c.len_utf16() > room {
                return false;
            }
            room -= c.len_utf16();
            true
        })
        .collect::<String>();
    format!("{left}{accepted}{right}")
}

pub struct TextEntryApi {
    control: ElementRef,
}
#[methods]
impl TextEntryApi {
    /// Focus the native input.
    pub fn focus(&self) {
        self.control.focus();
    }
    /// Release input focus.
    pub fn blur(&self) {
        self.control.blur();
    }
    /// Set the native selection in UTF-16 offsets.
    pub fn set_selection_range(&self, start: u32, end: u32) {
        self.control.set_selection(start, end);
    }
}

/// A composite with a custom editor can observe navigation while its input has focus.
#[derive(Clone, Copy)]
pub(super) struct ObserveEditorKeys;

/// Desktop text editors keep their editing keys. Observe named keys while the
/// field has focus and let its native editing and focus actions proceed.
pub(super) fn bind_editor_keys(
    owns_navigation: bool,
    observes_keys: bool,
    handler: impl Fn(&'static str, bool) + Copy + 'static,
) {
    for (stroke, key) in [
        ("up", "ArrowUp"),
        ("down", "ArrowDown"),
        ("pageup", "PageUp"),
        ("pagedown", "PageDown"),
        ("escape", "Escape"),
        ("tab", "Tab"),
        ("shift+tab", "Tab"),
        ("left", "ArrowLeft"),
        ("right", "ArrowRight"),
        ("home", "Home"),
        ("end", "End"),
        ("delete", "Delete"),
    ] {
        let navigation = matches!(
            key,
            "ArrowUp" | "ArrowDown" | "PageUp" | "PageDown" | "Escape" | "Tab"
        );
        let owned = owns_navigation && navigation;
        if !owned && !observes_keys {
            continue;
        }
        on_key_with(
            stroke,
            KeyOptions {
                when: nsh_core::keymap::When::Always,
                for_focus: true,
                pass_through: !owned || key == "Tab",
                repeat: !matches!(key, "Escape" | "Tab"),
                ..Default::default()
            },
            move |_| handler(key, stroke == "shift+tab"),
        );
    }
}

/// A native field can report a logical key without a physical keyboard code.
pub(super) fn editor_key(key: &str, shift: bool) -> KeyEvent {
    let mut keyboard = KeyEvent::default();
    keyboard.key = key.to_owned().into();
    keyboard.modifiers.shift = shift;
    keyboard
}

/// A controlled single-line native input with IME-aware submission.
#[component(methods=TextEntryApi)]
pub fn TextInput(props: TextInputProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::typeahead_menu::warn_if_outside_custom_listbox();
    let control = element_ref();
    cx.methods(TextEntryApi { control });
    edit(
        props.entry(),
        Editor::Line {
            kind: props.input_type,
            clear: props.has_clear,
            enter: props.on_enter,
            key: props.on_key_down,
        },
        control,
        cx.__host(),
    )
}
/// A multiline native editor with optional grapheme counter and hard edit limit.
#[component(methods=TextEntryApi)]
pub fn TextArea(props: TextAreaProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::typeahead_menu::warn_if_outside_custom_listbox();
    let control = element_ref();
    cx.methods(TextEntryApi { control });
    edit(
        props.entry(),
        Editor::Area {
            rows: props.rows,
            limit: props.max_length,
            hard_limit: props.html_max_length,
            paste: props.on_paste,
        },
        control,
        cx.__host(),
    )
}

fn edit(
    props: Entry,
    editor: Editor,
    control: ElementRef,
    host: nsh_core::NodeId,
) -> impl IntoElement {
    let input_group = use_context::<super::input_group::InputGroupState>();
    let mut field = props.field;
    if let Some(group) = input_group {
        let own_disabled = field.disabled;
        field.disabled = Prop::bind(move || own_disabled.get() || group.disabled.get());
    }
    let effective_size = computed(move || {
        props
            .size
            .get()
            .or_else(|| input_group.map(|g| g.size.get()))
            .unwrap_or_default()
    });
    let multiline = matches!(editor, Editor::Area { .. });
    let owner = Owner::current();
    let composing = signal(false);
    let focused = signal(false);
    let edit_echo = signal(None::<SharedString>);
    let revision = stored(0u64);
    let lifecycle = OptimisticAction::<SharedString>::new();
    let displayed = move || lifecycle.value(|| props.value.get());
    let busy = move || props.loading.get() || displayed() != props.value.get();
    super::field::announce_busy(busy);
    let frozen = move || props.readonly.get() || field.disabled.get();
    let event = move |value: SharedString, key: Option<&KeyEvent>, paste: Option<&PasteEvent>| {
        let name = if field.disabled.get() {
            None
        } else {
            props.name.get()
        };
        TextEntryEvent::snapshot(name, value, key, composing.get(), paste)
    };
    let zone = stored(None::<u8>);
    let change = move |value: SharedString, native_value: SharedString| {
        if frozen() {
            return;
        }
        let generation = revision.get() + 1;
        revision.replace(generation);
        edit_echo.set(Some(native_value));
        let settle = move || {
            after_answer(move || {
                if revision.get() == generation {
                    edit_echo.set(None);
                }
            })
        };
        if value == displayed() {
            owner.run(settle);
            return;
        }
        if let Editor::Area { limit, .. } = editor
            && let Some(max) = limit.get()
        {
            let n = value.graphemes(true).count() as u64;
            let max = u64::from(max);
            let next = if n > max {
                2
            } else if n * 5 >= max * 4 {
                1
            } else {
                0
            };
            if zone.replace(Some(next)) != Some(next) {
                let message = match next {
                    1 => Some(format!(
                        "{} {}",
                        max - n,
                        local("characters remaining", "个字符可用")
                    )),
                    2 => Some(format!(
                        "{} {}",
                        n - max,
                        local("characters over limit", "个字符超出限制")
                    )),
                    _ => None,
                };
                if let Some(message) = message {
                    announce_for_accessibility(message);
                }
            }
        }
        let e = event(value.clone(), None, None);
        let action = props.action.get_untracked();
        let callback = props.change.get_untracked();
        let called = callback
            .map(|f| f.call_with_after((value.clone(), e.clone()), Some(e.seal_callback())));
        owner.run(|| {
            spawn(async move {
                if let Some(called) = called {
                    if let Err(err) = called.await {
                        eprintln!("Text entry onChange: {err}");
                        settle();
                        return;
                    }
                }
                if let Some(action) = action.filter(|_| !e.action_prevented()) {
                    lifecycle.begin_action(value.clone());
                    settle();
                    let result = action.call((value, e)).await;
                    lifecycle.end_action();
                    if let Err(err) = result {
                        eprintln!("Text entry changeAction: {err}");
                    }
                } else {
                    settle();
                }
            })
        });
    };
    let notify = move |handler: Option<TextEntryHandler>, e: TextEntryEvent| {
        if let Some(handler) = handler {
            let job = handler.call(e);
            spawn(async move {
                if let Err(err) = job.await {
                    eprintln!("Text entry event: {err}");
                }
            });
        }
    };
    let counter = move || {
        if super::selectable_card::is_in_label_field() {
            return None;
        }
        if let Editor::Area { limit, .. } = editor {
            limit
                .get()
                .map(|max| (displayed().graphemes(true).count(), max))
        } else {
            None
        }
    };
    let over_limit = move || counter().is_some_and(|(count, max)| count > max as usize);
    let count_text = move || counter().map_or_else(String::new, |(n, max)| format!("{n}/{max}"));
    let resized = signal(None::<f32>);
    let drag_start = stored(0_f32);
    let row_height = move || match editor {
        Editor::Area { rows, .. } => px(rows.get().max(1) as f32 * 20.
            + if effective_size.get() == FieldSize::Lg {
                16.
            } else {
                8.
            }),
        Editor::Line { .. } => px((effective_size.get().height().0 - 2.0).max(16.0)),
    };
    let height = move || resized.get().map(px).unwrap_or_else(row_height);
    let is_rtl = effective_rtl;
    let in_group = input_group.is_some() && !multiline;
    let has_status_icon = move || {
        !in_group
            && field.placement.get() != crate::FieldStatusPlacement::Detached
            && field.status.get().is_some()
    };
    let host_focus_id = super::content_renderer::alloc_text_entry_focus_id();
    let focus_key = move || {
        super::content_renderer::TextEntryFocusKey::new(
            field.label.get_untracked(),
            props.placeholder.get_untracked(),
        )
    };
    let restored_focus =
        super::content_renderer::take_text_entry_focus_restore(host_focus_id, &focus_key());
    let mut input = input()
        .element_ref(&control)
        .flex_1()
        .min_w(px(0.))
        .h(height)
        .text_color(control_foreground)
        .style_with(|s| s.placeholder_color(theme::secondary_foreground))
        .text_size(body_input_font_size)
        .placeholder(move || props.placeholder.get().unwrap_or_default().to_string())
        .value(move || edit_echo.get().unwrap_or_else(displayed).to_string())
        .multiline(multiline)
        .masked(move || editor.kind() == TextInputType::Password)
        .label(move || field.name())
        .role(move || {
            if editor.kind() == TextInputType::Search {
                AccessibilityRole::Search
            } else {
                AccessibilityRole::Textbox
            }
        })
        .optional_accessibility_description(move || {
            let mut parts = field
                .description(props.reason.get(), props.readonly.get())
                .unwrap_or_default()
                .to_string();
            if counter().is_some() {
                parts.push(' ');
                parts.push_str(&count_text());
            }
            (!parts.trim().is_empty()).then(|| parts.into())
        })
        .accessibility_state(move || AccessibilityState {
            invalid: field.invalid() || over_limit(),
            busy: busy(),
            ..Default::default()
        })
        // Disabled and read-only inputs keep their Tab stop (spec:AST-085 / architecture-invariants §5):
        // explicit `.focusable(true)` keeps `readonly(true)` inputs in Tab order on desktop/headless
        // as well as Web, while readonly + guarded callbacks prevent editing and
        // disabled_accessibility_description announces disabled state for disabledMessage tooltips.
        .focusable(true)
        .project_data("disabled", field.disabled)
        .style_when(move || field.disabled.get(), |s| s.cursor(Cursor::Default))
        .readonly(frozen)
        .auto_focus(move || restored_focus || props.autofocus.get())
        .keyboard_type(move || match props.mode.get() {
            Some(EntryInputMode::Numeric) => KeyboardType::Number,
            Some(EntryInputMode::Decimal) => KeyboardType::Decimal,
            Some(EntryInputMode::Tel) => KeyboardType::Phone,
            Some(EntryInputMode::Url) => KeyboardType::Url,
            Some(EntryInputMode::Email) => KeyboardType::Email,
            Some(_) => KeyboardType::Default,
            None => match editor.kind() {
                TextInputType::Tel => KeyboardType::Phone,
                TextInputType::Url => KeyboardType::Url,
                TextInputType::Email => KeyboardType::Email,
                _ => KeyboardType::Default,
            },
        })
        .return_key_type(move || {
            props
                .hint
                .get()
                .map_or(ReturnKeyType::Default, EnterKeyHint::native)
        })
        .auto_capitalize(move || match props.capitals.get() {
            Some(EntryCapitalize::None | EntryCapitalize::Off) => AutoCapitalize::None,
            Some(EntryCapitalize::Words) => AutoCapitalize::Words,
            Some(EntryCapitalize::Characters) => AutoCapitalize::Characters,
            None if matches!(
                editor.kind(),
                TextInputType::Email | TextInputType::Password | TextInputType::Url
            ) =>
            {
                AutoCapitalize::None
            }
            _ => AutoCapitalize::Sentences,
        })
        .auto_correct(move || {
            props
                .correct
                .get()
                .or_else(|| props.spell.get())
                .unwrap_or(!matches!(editor.kind(), TextInputType::Password))
        })
        .auto_fill(move || {
            props
                .complete
                .get()
                .as_deref()
                .and_then(AutoFill::parse)
                .unwrap_or_default()
        })
        .submit_behavior(if multiline {
            SubmitBehavior::Newline
        } else {
            SubmitBehavior::Submit
        })
        .on_composition_change(move |e: &nsh_core::element::Composition| composing.set(e.composing))
        .on_change(move |next: &str| {
            let accepted = if let Editor::Area { hard_limit, .. } = editor
                && let Some(limit) = hard_limit.get()
            {
                limit_edit(&displayed(), next, limit)
            } else {
                next.to_owned()
            };
            change(accepted.into(), next.to_owned().into());
        })
        .on_focus(move || {
            focused.set(true);
            super::content_renderer::note_text_entry_focus(host_focus_id, focus_key());
            notify(props.focus.get(), event(displayed(), None, None));
        })
        .on_blur(move || {
            focused.set(false);
            composing.set(false);
            super::content_renderer::note_text_entry_blur(host_focus_id);
            notify(props.blur.get(), event(displayed(), None, None));
        });
    match editor {
        Editor::Line { enter, key, .. } => {
            let editor_owns_keys = use_context::<ObserveEditorKeys>().is_some()
                && matches!(
                    os(),
                    nsh_core::platform::Os::Web | nsh_core::platform::Os::MacOs
                );
            let report_key = move |name: &str, shift| {
                if let Some(listener) = key.get_untracked()
                    && !field.disabled.get_untracked()
                {
                    let keyboard = editor_key(name, shift);
                    let call = listener.call(event(displayed(), Some(&keyboard), None));
                    owner.run(|| {
                        spawn(async move {
                            let _ = call.await;
                        })
                    });
                }
            };
            if editor_owns_keys {
                effect(move || {
                    if focused.get()
                        && !composing.get()
                        && !field.disabled.get()
                        && key.get().is_some()
                    {
                        bind_editor_keys(false, true, move |name, shift| report_key(name, shift));
                    }
                });
                input = input.on_key_press(move |name: &str| {
                    if name.chars().count() == 1 || name == "Backspace" {
                        report_key(name, false);
                    }
                });
            }
            let last_enter_modified = stored(false);
            input = input
                .on_key_down(move |e: &KeyEvent| {
                    if matches!(e.key.as_str(), "Enter" | "Return") {
                        last_enter_modified
                            .replace(e.modifiers.ctrl || e.modifiers.cmd || e.modifiers.alt);
                    }
                    if !field.disabled.get() {
                        notify(key.get(), event(displayed(), Some(e), None));
                    }
                })
                .on_submit(move |_: &str| {
                    let modified = last_enter_modified.replace(false);
                    if !field.disabled.get()
                        && !composing.get()
                        && let Some(f) = enter.get()
                    {
                        let job = f.call(());
                        spawn(async move {
                            if let Err(err) = job.await {
                                eprintln!("TextInput onEnter: {err}");
                            }
                        });
                    }
                    if editor_owns_keys && !composing.get_untracked() && !modified {
                        report_key("Enter", false);
                    }
                });
        }
        Editor::Area { paste, .. } => {
            input = input
                .paste_behavior(move || {
                    if paste.get().is_some() {
                        PasteBehavior::Report
                    } else {
                        PasteBehavior::Insert
                    }
                })
                .on_paste(move |p: &PasteEvent| {
                    if frozen() {
                        return;
                    }
                    if let Some(f) = paste.get() {
                        let e = event(displayed(), None, Some(p));
                        let text = p.text.clone();
                        let seal = e.seal_callback();
                        let job = f.call_with_after(e.clone(), Some(seal));
                        spawn(async move {
                            match job.await {
                                Ok(()) if !e.action_prevented() && !frozen() => {
                                    control.insert_text(text)
                                }
                                Err(err) => eprintln!("TextArea onPaste: {err}"),
                                _ => {}
                            }
                        });
                    }
                });
        }
    }
    let mut control_box = view()
        .app_class(move || {
            let extra = in_group.then(input_group_item_class);
            match (props.control_class.get(), extra) {
                (Some(c), Some(e)) => Some(format!("{c} {e}").into()),
                (Some(c), None) => Some(c),
                (None, Some(e)) => Some(e),
                (None, None) => None,
            }
        })
        .inline_style(props.control_style)
        .z_index(1)
        .border(px(1.))
        .border_color(move || field.status_color())
        .bg(control_surface)
        .text_color(control_foreground)
        .project_data("disabled", field.disabled)
        .style_with(|s| theme::transition_surface(s, theme::MotionSpec::FAST))
        .hover(move |s| {
            s.inset_ring(move || {
                if focused.get() || !field.disabled.get() {
                    px(2.)
                } else {
                    px(0.)
                }
            })
            .inset_ring_color(move || {
                if focused.get() {
                    accent_muted()
                } else {
                    hover_inset_ring_color(field.status.get())
                }
            })
        })
        .style_when(move || focused.get(), move |s| {
            s.z_index(2)
                .border_color(move || {
                    if field.status.get().is_some() {
                        field.status_color()
                    } else {
                        theme::accent()
                    }
                })
                .inset_ring(px(2.))
                .inset_ring_color(accent_muted)
        })
        .opacity(move || if field.disabled.get() { 0.5_f32 } else { 1. })
        .style_when(move || field.disabled.get(), |s| s.cursor(Cursor::Default))
        .tooltip(tip(move || {
            if field.disabled.get() {
                props.reason.get().unwrap_or_default()
            } else {
                SharedString::default()
            }
        }));

    if in_group {
        control_box = control_box
            .min_w(px(0.))
            .w(move || field.width.get().map_or(Length::Auto, Length::from))
            .style_when(move || field.width.get().is_none(), |s| s.flex_1())
            .style_when(
                move || field.width.get().is_some(),
                |s| s.flex_shrink(1.0_f32),
            );
    } else {
        control_box = control_box.rounded(theme::radius_element);
    }

    if multiline {
        let textarea_input = input
            .w(relative(1.))
            .pt(move || {
                px(if effective_size.get() == FieldSize::Lg {
                    8.
                } else {
                    4.
                })
            })
            .pb(move || {
                if counter().is_some() {
                    px(28.)
                } else if effective_size.get() == FieldSize::Lg {
                    px(8.)
                } else {
                    px(4.)
                }
            })
            .style_with(move |s| {
                let start_pad = if props.icon.get().is_some() { 32. } else { 8. };
                let end_pad = match (busy(), has_status_icon()) {
                    (true, true) => 56.,
                    (true, false) | (false, true) => 32.,
                    (false, false) => 8.,
                };
                if is_rtl() {
                    s.pr(px(start_pad)).pl(px(end_pad))
                } else {
                    s.pl(px(start_pad)).pr(px(end_pad))
                }
            });
        control_box = control_box
            .relative()
            .child(textarea_input)
            .child(when(
                move || props.icon.get().is_some(),
                move || {
                    view()
                        .absolute()
                        .top(px(8.))
                        .style_with(move |s| {
                            if is_rtl() {
                                s.right(px(8.))
                            } else {
                                s.left(px(8.))
                            }
                        })
                        .pointer_events(PointerEvents::None)
                        .child(
                            secondary_icon_slot()
                                .content(props.icon)
                                .host(host)
                                .key_name("entry-icon"),
                        )
                },
            ))
            .child(when(
                move || busy() || has_status_icon(),
                move || {
                    view()
                        .absolute()
                        .top(px(8.))
                        .style_with(move |s| {
                            if is_rtl() {
                                s.left(px(8.))
                            } else {
                                s.right(px(8.))
                            }
                        })
                        .pointer_events(PointerEvents::BoxNone)
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .child(when(busy, || {
                            super::button::spinner_sized(px(14.), theme::secondary_foreground)
                        }))
                        .child(field.indicator())
                },
            ))
            .child(when(
                move || counter().is_some(),
                move || {
                    view()
                        .absolute()
                        .bottom(px(0.))
                        .h(px(28.))
                        .bg(control_surface)
                        .pointer_events(PointerEvents::BoxNone)
                        .style_with(move |s| {
                            let radius = px((theme::radius_element().0 - 1.).max(0.));
                            if is_rtl() {
                                s.left(px(16.)).right(px(0.)).rounded_br(radius)
                            } else {
                                s.left(px(0.)).right(px(16.)).rounded_bl(radius)
                            }
                        })
                },
            ))
            .child(when(
                move || counter().is_some(),
                move || {
                    view()
                        .absolute()
                        .bottom(px(4.))
                        .style_with(move |s| {
                            if is_rtl() {
                                s.left(px(20.))
                            } else {
                                s.right(px(20.))
                            }
                        })
                        .pointer_events(PointerEvents::BoxNone)
                        .flex_row()
                        .items_center()
                        .gap(px(4.))
                        .text_size(px(12.))
                        .text_color(move || {
                            if over_limit() {
                                theme::danger()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .child(when(over_limit, || {
                            crate::icon("warning")
                                .size(crate::IconSize::Sm)
                                .color(crate::IconColor::Error)
                        }))
                        .child(text(count_text))
                },
            ))
            .child(
                view()
                    .absolute()
                    .bottom(px(0.))
                    .style_with(move |s| {
                        if is_rtl() {
                            s.left(px(0.))
                        } else {
                            s.right(px(0.))
                        }
                    })
                    .w(px(16.))
                    .h(px(12.))
                    .justify_center()
                    .items_center()
                    .cursor(move || {
                        if field.disabled.get() {
                            Cursor::Default
                        } else {
                            Cursor::NsResize
                        }
                    })
                    .label(local("Resize text area", "调整文本框高度"))
                    .focusable(false)
                    .claim_touches(TouchClaim::on_start().ask(move |claim: &ClaimRequest| {
                        if !field.disabled.get_untracked() {
                            claim.claim();
                        }
                    }))
                    .keep_touches(true)
                    .on_responder_grant(move |_: &ResponderEvent| {
                        if !field.disabled.get_untracked() {
                            drag_start.replace(height().0);
                        }
                    })
                    .on_responder_move(move |e: &ResponderEvent| {
                        if !field.disabled.get_untracked() {
                            resized.set(Some((drag_start.get() + e.gesture.delta.y.0).max(28.)));
                        }
                    })
                    .child(view().w(px(8.)).h(px(2.)).bg(theme::border)),
            );
    } else {
        control_box = control_box.child(
            view()
                .style_with(move |s| inline_row(s, is_rtl()))
                .items_center()
                .gap(px(6.))
                .px(px(8.))
                .child(when(
                    move || props.icon.get().is_some(),
                    move || {
                        secondary_icon_slot()
                            .content(props.icon)
                            .host(host)
                            .key_name("entry-icon")
                    },
                ))
                .child(input)
                .child(when(busy, || {
                    super::button::spinner_sized(px(14.), theme::secondary_foreground)
                }))
                .child(when(
                    move || {
                        matches!(editor, Editor::Line { clear, .. } if clear.get())
                            && !displayed().is_empty()
                            && !frozen()
                    },
                    move || {
                        input_clear_button(
                            move || format!("{} {}", local("Clear", "清除"), field.label.get()),
                            move || {
                                if !frozen() {
                                    change(SharedString::default(), SharedString::default());
                                    control.focus();
                                }
                            },
                        )
                    },
                ))
                .child(field.indicator()),
        );
    }

    if in_group {
        control_box.into_element()
    } else {
        field
            .wrap_sized(
                control_box,
                move || control.focus(),
                None,
                FieldLabelIds::default(),
                host,
                effective_size,
            )
            .into_element()
    }
}
