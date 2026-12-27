use super::{chat::words, chat_composer::ComposerContext, chat_tokens::*, interaction};
use crate::{CallbackProp, EnterKeyHint, theme};
use nsh_core::{
    LineHeight, PasteBehavior, PasteEvent, SubmitBehavior,
    element::{JsHost, JsIn, JsOwned, PropError, Selection, TsTypes, input},
    keymap::When,
    prelude::*,
};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct ChatInputFile {
    pub name: SharedString,
    pub r#type: SharedString,
    pub size: f64,
    pub bytes: Option<Vec<u8>>,
    pub uri: Option<SharedString>,
}
impl JsValue for ChatInputFile {
    fn ts_type(t: &mut TsTypes) -> String {
        t.declare("ChatInputFile", |_|"export type ChatInputFile = File | {name:string; type:string; size:number; uri:string | null};".into())
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("a file supplied by the input host"))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(bytes) = &self.bytes {
            let data = nsh_core::ImageData::new(bytes.clone());
            return h
                .new_file(&data, &self.r#type, &self.name, None)
                .map(|raw| JsOwned::new(h, raw));
        }
        let object = JsOwned::new(h, h.new_object()?);
        for (key, value) in [
            ("name", self.name.to_js(h)?),
            ("type", self.r#type.to_js(h)?),
            ("size", self.size.to_js(h)?),
            ("uri", self.uri.to_js(h)?),
        ] {
            h.set_field(object.get().raw(), key, value.into_raw())?;
        }
        Ok(object)
    }
}

#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatInputKey {
    pub key: SharedString,
    pub code: SharedString,
    pub shift_key: bool,
    pub ctrl_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub default_prevented: bool,
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatPasteHandler {
    pub on_paste: CallbackProp<(ChatInputPaste, SharedString), bool>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ChatPasteAsToken {
    Disabled,
    Custom(ChatPasteHandler),
}
impl JsValue for ChatPasteAsToken {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("false | {}", ChatPasteHandler::ts_type(t))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if v.kind() == nsh_core::element::JsKind::Bool {
            if bool::from_js(v)? {
                return Err(v.expected("false or an onPaste handler"));
            }
            return Ok(Self::Disabled);
        }
        ChatPasteHandler::from_js(v).map(Self::Custom)
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Disabled => false.to_js(h),
            Self::Custom(c) => c.to_js(h),
        }
    }
}
#[derive(Clone, Debug, PartialEq, JsObject)]
pub struct ChatInputPaste {
    pub text: SharedString,
    pub html: SharedString,
    pub files: Vec<ChatInputFile>,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerInputProps {
    /// Receives the mounted editor control and null on detach.
    pub handle_ref: Prop<Option<super::chat_input_ref::ChatInputHandleRef>>,
    /// Serialized draft. Omit to use the local draft or the surrounding composer.
    pub value: Prop<Option<SharedString>>,
    /// Hint displayed while the input is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Accessible name or visible label of the control.
    pub label: Prop<Option<SharedString>>,
    /// Prevent edits and sending. The stop action is still available.
    pub is_disabled: Prop<Option<bool>>,
    /// Maximum editor height in lines. Defaults to eight.
    pub max_rows: Prop<Option<u32>>,
    /// Recall sent drafts with the arrow keys at the text boundaries. Defaults to true.
    pub has_history: Prop<Option<bool>>,
    /// Native return key caption. Defaults to send.
    pub enter_key_hint: Prop<Option<EnterKeyHint>>,
    /// Receive the trimmed message on Return. Overrides the composer submit handler.
    pub on_submit: Prop<Option<CallbackProp<SharedString>>>,
    /// Inspect a plain-text paste before insertion. Return true to consume it.
    pub on_paste: Prop<Option<CallbackProp<(ChatInputPaste, SharedString), Option<bool>>>>,
    /// Set false to paste text literally or provide an onPaste converter.
    pub paste_as_token: Prop<Option<ChatPasteAsToken>>,
    /// Delay before querying a trigger source. Defaults to 150 milliseconds.
    pub debounce_ms: Prop<Option<u32>>,
    /// Sources for completion menus such as mentions and slash commands.
    #[prop(default)]
    pub triggers: Prop<Vec<ChatComposerTrigger>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatComposerInputEvent {
    /// The requested draft value.
    #[args(event)]
    Change(SharedString),
    /// Files received by a paste or drop.
    #[args(event)]
    Files(Vec<ChatInputFile>),
    /// A native hardware key notification with its mounted capture decision.
    #[args(event)]
    KeyDown(ChatInputKey),
}
#[derive(Clone, Copy)]
pub struct ChatComposerInputHandle {
    field: ElementRef,
    pub(crate) value: Memo<SharedString>,
    pub(crate) disabled: Memo<bool>,
    badges: Signal<Vec<(String, ChatComposerToken)>>,
    serial: Stored<usize>,
}
#[methods]
impl ChatComposerInputHandle {
    /// Focus the native input.
    pub fn focus(&self) {
        if self.disabled.try_get() == Some(false) {
            self.field.focus();
        }
    }
    /// Read the serialized draft.
    pub fn get_value(&self) -> SharedString {
        self.value.try_get().unwrap_or_default()
    }
    /// Replace the selected range with text.
    pub fn insert_text(&self, value: String) {
        if self.disabled.try_get() == Some(false) {
            self.field.insert_text(value);
        }
    }
    /// Insert a token at the selection and return its identifier.
    pub fn insert_token(&self, token: ChatComposerToken) -> Option<String> {
        if self.disabled.try_get() != Some(false) || token.value().is_empty() {
            return None;
        }
        self.insert_text(format!("{} ", token.value()));
        Some(self.remember(token))
    }
    /// Remove a token badge while keeping its serialized text.
    pub fn expand_token(&self, id: String) {
        if self.disabled.try_get() == Some(false) {
            self.badges
                .update(|items| items.retain(|(key, _)| key != &id));
        }
    }
}
impl ChatComposerInputHandle {
    pub(crate) fn insert_identified_token(self, id: String, token: ChatComposerToken) {
        if self.disabled.try_get() == Some(false) {
            self.insert_text(format!("{} ", token.value()));
            self.badges.update(|items| items.push((id, token)));
        }
    }
    fn remember(self, token: ChatComposerToken) -> String {
        let id = format!(
            "token-{}",
            self.serial.with(|n| {
                *n += 1;
                *n
            })
        );
        self.badges.update(|items| items.push((id.clone(), token)));
        id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Query {
    index: usize,
    start: u32,
    end: u32,
    text: String,
}
fn trigger_at(value: &str, caret: u32, triggers: &[ChatComposerTrigger]) -> Option<Query> {
    let prefix = &value[..byte_at_utf16(value, caret)];
    let mut active: Option<(usize, usize, u32)> = None;
    let mut previous = None;
    let mut units = 0u32;
    for (byte, ch) in prefix.char_indices() {
        if ch == '\n' {
            active = None;
        } else if let Some((index, _, _)) = active
            && !triggers[index].has_multi_word_query.unwrap_or(false)
        {
            if matches!(ch, ' ' | '\t') {
                active = None;
            }
            previous = Some(ch);
            units += ch.len_utf16() as u32;
            continue;
        } else {
            if active.is_some_and(|(_, _, start)| units - start > 64) {
                active = None;
            }
            if previous.is_none_or(|p| matches!(p, ' ' | '\t' | '\n'))
                && let Some(index) = triggers
                    .iter()
                    .position(|t| t.character.chars().eq(std::iter::once(ch)))
                && active.is_none_or(|(i, _, _)| i == index)
            {
                active = Some((index, byte, units));
            }
        }
        previous = Some(ch);
        units += ch.len_utf16() as u32;
    }
    let (index, start_byte, start) = active?;
    let text = &prefix[start_byte + triggers[index].character.len()..];
    if triggers[index].has_multi_word_query.unwrap_or(false) && text.encode_utf16().count() > 64 {
        return None;
    }
    Some(Query {
        index,
        start,
        end: caret,
        text: text.into(),
    })
}

fn byte_at_utf16(text: &str, offset: u32) -> usize {
    let mut position = 0;
    for (byte, c) in text.char_indices() {
        position += c.len_utf16() as u32;
        if position > offset {
            return byte;
        }
    }
    text.len()
}
fn key_options() -> KeyOptions {
    KeyOptions {
        when: When::Always,
        for_focus: true,
        ..Default::default()
    }
}

/// Native multiline editor with history, paste handling and trigger completions.
#[component(methods = ChatComposerInputHandle)]
pub fn ChatComposerInput(
    props: ChatComposerInputProps,
    cx: Scope<ChatComposerInputEvent>,
) -> impl IntoElement {
    let ctx = use_context::<ComposerContext>();
    let internal = signal(SharedString::default());
    let value = computed(move || {
        props
            .value
            .get()
            .or_else(|| ctx.map(|c| c.value.get()))
            .unwrap_or_else(|| internal.get())
    });
    let disabled = computed(move || {
        props
            .is_disabled
            .get()
            .unwrap_or_else(|| ctx.is_some_and(|c| c.disabled.get()))
    });
    let last_edit = stored(None::<SharedString>);
    let change = move |s: SharedString| {
        last_edit.replace(Some(s.clone()));
        if props.value.get_untracked().is_none() {
            if let Some(c) = ctx {
                c.change(s.clone());
            } else {
                internal.set(s.clone());
            }
        }
        cx.emit(ChatComposerInputEvent::Change(s));
    };
    let field = ctx.map_or_else(element_ref, |c| c.editor);
    let api = ChatComposerInputHandle {
        field,
        value,
        disabled,
        badges: signal(Vec::new()),
        serial: stored(0),
    };
    cx.methods(api);
    effect(move || {
        if let Some(handle) = props.handle_ref.get() {
            handle.attach(Some(api));
            cleanup(move || handle.attach(None));
        }
    });
    let focused = signal(false);
    let composing = signal(false);
    let selection = signal((0u32, 0u32));
    let has_history = move || props.has_history.get().unwrap_or(true);
    let history = stored(Vec::<SharedString>::new());
    let index = signal(None::<usize>);
    let draft = stored(SharedString::default());
    let triggers = props.triggers;
    effect(move || {
        let current = value.get();
        let sources = triggers.get();
        if last_edit.replace(None).as_ref() == Some(&current) {
            api.badges.update(|items| {
                items.retain(|(_, token)| current.contains(token.value().as_ref()))
            });
            return;
        }
        api.badges.set(Vec::new());
        if sources.iter().all(|t| t.deserialize.is_none()) {
            return;
        }
        spawn(async move {
            for word in current.split_whitespace() {
                for source in &sources {
                    let Some(parse) = &source.deserialize else {
                        continue;
                    };
                    let token = parse.call(word.to_owned().into()).await.ok().flatten();
                    if value.get_untracked() != current {
                        return;
                    }
                    if let Some(token) = token.filter(|t| t.value().as_ref() == word) {
                        api.remember(token);
                        break;
                    }
                }
            }
        });
    });
    let query = computed(move || {
        if !focused.get() || composing.get() {
            return None;
        }
        let (start, end) = selection.get();
        if start != end {
            return None;
        }
        trigger_at(&value.get(), end, &triggers.get())
    });
    let dismissed = signal(None::<Query>);
    effect(move || {
        if disabled.get() {
            dismissed.set(query.get());
        }
    });
    let active = computed(move || {
        if disabled.get() {
            None
        } else {
            query.get().filter(|q| dismissed.get().as_ref() != Some(q))
        }
    });
    let results = signal(Vec::<ChatComposerTriggerItem>::new());
    let loading = signal(false);
    let highlight = signal(0usize);
    effect(move || {
        let current = active.get();
        results.set(Vec::new());
        highlight.set(0);
        loading.set(current.is_some());
        let Some(current) = current else {
            return;
        };
        let trigger = triggers.get()[current.index].clone();
        let delay = props.debounce_ms.get().unwrap_or(150);
        if let Some(cancel) = trigger.search_source.cancel.clone() {
            cleanup(move || {
                spawn(async move {
                    let _ = cancel.call(()).await;
                });
            });
        }
        spawn(async move {
            if !current.text.is_empty() && delay > 0 {
                timer(Duration::from_millis(delay.into())).await;
            }
            if active.get_untracked().as_ref() != Some(&current) {
                return;
            }
            let items = if current.text.is_empty() {
                trigger.search_source.bootstrap.call(()).await
            } else {
                trigger
                    .search_source
                    .search
                    .call(current.text.clone().into())
                    .await
            };
            if active.get_untracked().as_ref() == Some(&current) {
                results.set(items.unwrap_or_default());
                loading.set(false);
            }
        });
    });
    let choose = move |item: ChatComposerTriggerItem| {
        let Some(q) = active.get_untracked() else {
            return;
        };
        let trigger = triggers.get_untracked()[q.index].clone();
        let before = value.get_untracked();
        spawn(async move {
            let Ok(result) = trigger.on_select.call(item).await else {
                return;
            };
            if disabled.get_untracked()
                || value.get_untracked() != before
                || query.get_untracked() != Some(q.clone())
            {
                return;
            }
            dismissed.set(Some(q.clone()));
            let inserted = match result {
                ChatTriggerSelection::Text(text) => text.to_string(),
                ChatTriggerSelection::Token(token) => {
                    let inserted = format!("{} ", token.value());
                    api.remember(token);
                    inserted
                }
            };
            let caret = q.start + inserted.encode_utf16().count() as u32;
            let mut updated = before.to_string();
            updated.replace_range(
                byte_at_utf16(&before, q.start)..byte_at_utf16(&before, q.end),
                &inserted,
            );
            change(updated.into());
            after_answer(move || field.set_selection(caret, caret));
            field.focus();
        });
    };
    let submit = move |raw: &str| {
        if disabled.get_untracked() || composing.get_untracked() {
            return;
        }
        if active.get_untracked().is_some()
            && let Some(item) = results
                .get_untracked()
                .get(highlight.get_untracked())
                .cloned()
        {
            choose(item);
            return;
        }
        let text = raw.trim();
        if text.is_empty() {
            return;
        }
        let sent: SharedString = text.to_owned().into();
        if has_history() {
            history.with(|h| h.push(sent.clone()));
            index.set(None);
            draft.replace(SharedString::default());
        }
        dismissed.set(query.get_untracked());
        api.badges.set(Vec::new());
        if let Some(handler) = props.on_submit.get_untracked() {
            spawn(async move {
                let _ = handler.call(sent).await;
                change("".into());
            });
        } else if let Some(c) = ctx {
            c.submit(&sent);
            cx.emit(ChatComposerInputEvent::Change("".into()));
        } else {
            change("".into());
        }
    };
    effect(move || {
        if !focused.get() || disabled.get() || composing.get() {
            return;
        }
        // Multiline Submit handles Return, Shift+Return and IME in the native input.
        if let Some(q) = active.get() {
            on_key_with("escape", key_options(), move |_| {
                dismissed.set(Some(q.clone()))
            });
            let len = results.get().len();
            if len > 0 {
                on_key_with("down", key_options(), move |_| {
                    highlight.update(|n| *n = (*n + 1) % len)
                });
                on_key_with("up", key_options(), move |_| {
                    highlight.update(|n| *n = (*n + len - 1) % len)
                });
            }
            return;
        }
        if !has_history() {
            return;
        }
        let (start, end) = selection.get();
        let current = value.get();
        // A controlled value reset may arrive before the native selection event.
        let length = current.encode_utf16().count() as u32;
        let (start, end) = (start.min(length), end.min(length));
        let count = history.with(|h| h.len());
        let recall = move |s: SharedString| {
            let width = s.encode_utf16().count() as u32;
            change(s);
            last_edit.replace(None);
            selection.set((0, width));
            after_answer(move || field.set_selection(0, width));
        };
        if count > 0 && start == 0 && (end == 0 || end == length) {
            on_key_with("up", key_options(), move |_| {
                let next = index
                    .get_untracked()
                    .map_or(count - 1, |n| n.saturating_sub(1));
                if index.get_untracked().is_none() {
                    draft.replace(value.get_untracked());
                }
                index.set(Some(next));
                recall(history.with(|h| h[next].clone()));
            });
        }
        if let Some(n) = index.get()
            && end == length
            && (start == end || start == 0)
        {
            on_key_with("down", key_options(), move |_| {
                if n + 1 < count {
                    index.set(Some(n + 1));
                    recall(history.with(|h| h[n + 1].clone()));
                } else {
                    index.set(None);
                    recall(draft.get());
                }
            });
        }
    });
    let menu_ref = element_ref();
    let option_refs = signal(Vec::<ElementRef>::new());
    let mention_open = computed(move || active.get().is_some());
    let mention_presence =
        theme::LayerPresence::new(move || mention_open.get(), theme::DURATION_EXIT, false);
    let last_menu = stored(None::<(ChatComposerTrigger, Vec<ChatComposerTriggerItem>, bool)>);
    let input = input()
        .role(move || {
            if triggers.get().is_empty() {
                AccessibilityRole::Textbox
            } else {
                AccessibilityRole::Combobox
            }
        })
        .accessibility_controls(move || active.get().map(|_| menu_ref))
        .accessibility_active_descendant(move || {
            option_refs
                .get()
                .get(highlight.get())
                .copied()
                .filter(|_| active.get().is_some())
        })
        .element_ref(&field)
        .multiline(true)
        .submit_behavior(|| SubmitBehavior::Submit)
        .return_key_type(move || props.enter_key_hint.get().unwrap_or_default().native())
        .readonly(move || disabled.get())
        .focusable(true)
        .accessibility_state(move || AccessibilityState {
            disabled: disabled.get(),
            expanded: (!triggers.get().is_empty()).then(|| active.get().is_some()),
            ..Default::default()
        })
        .label(move || {
            props
                .label
                .get()
                .unwrap_or_else(|| words("Message input", "消息输入框").into())
        })
        .placeholder(move || {
            props
                .placeholder
                .get()
                .or_else(|| ctx.and_then(|c| c.placeholder.get()))
                .unwrap_or_else(|| words("Type a message…", "输入消息…").into())
                .to_string()
        })
        .value(move || value.get().to_string())
        .min_w(px(0.))
        .w_full()
        .min_h(px(22.))
        .max_h(move || {
            px(props.max_rows.get().unwrap_or(8) as f32 * 22.0)
        })
        .p(px(0.))
        .style_with(|s| s.placeholder_color(theme::text_disabled()))
        .text_size(super::field::body_input_font_size())
        .line_height(LineHeight::Multiple(22.0 / 14.0))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_composition_change(move |c: &Composition| composing.set(c.composing))
        .on_selection_change(move |s: &Selection| selection.set((s.start, s.end)))
        .on_change(move |text: &str| {
            if !disabled.get_untracked() {
                dismissed.set(None);
                change(text.to_owned().into());
            }
        })
        .on_key_down(move |e: &KeyEvent| {
            if !disabled.get_untracked() {
                cx.emit(ChatComposerInputEvent::KeyDown(ChatInputKey {
                    key: e.key.clone(),
                    code: e.code.clone(),
                    shift_key: e.modifiers.shift,
                    ctrl_key: e.modifiers.ctrl,
                    alt_key: e.modifiers.alt,
                    meta_key: e.modifiers.cmd,
                    default_prevented: e.default_prevented,
                }));
            }
        })
        .on_submit(submit)
        .paste_behavior(|| PasteBehavior::Report)
        .on_paste(move |e: &PasteEvent| {
            if disabled.get_untracked() {
                return;
            }
            let mut files: Vec<_> = e
                .files
                .iter()
                .chain(&e.too_large)
                .map(|f| ChatInputFile {
                    name: f.name.clone().into(),
                    r#type: f.mime.clone().into(),
                    size: f.len as f64,
                    bytes: (f.data.len() as u64 == f.len).then(|| f.data.clone()),
                    uri: None,
                })
                .collect();
            files.extend(e.uris.iter().map(|u| uri_file(u, "")));
            if !files.is_empty() {
                cx.emit(ChatComposerInputEvent::Files(files));
                return;
            }
            let text = e.text.clone();
            let paste = ChatInputPaste {
                text: text.clone().into(),
                html: e.html.clone().into(),
                files,
            };
            let paste_for_token = paste.clone();
            let apply = move || {
                if disabled.get_untracked() || text.is_empty() {
                    return;
                }
                let chars = text.encode_utf16().count();
                if let Some(ChatPasteAsToken::Custom(handler)) =
                    props.paste_as_token.get_untracked()
                {
                    spawn(async move {
                        if handler
                            .on_paste
                            .call((paste_for_token, text.clone().into()))
                            .await
                            != Ok(true)
                            && !disabled.get_untracked()
                        {
                            field.insert_text(text);
                        }
                    });
                } else if props.paste_as_token.get_untracked().is_none() && chars > 200 {
                    let lines = text.split('\n').count();
                    let count = if lines > 1 {
                        format!(
                            "{lines} {}, {chars} {}",
                            words("lines", "行"),
                            words("chars", "字符")
                        )
                    } else {
                        format!("{chars} {}", words("chars", "字符"))
                    };
                    api.insert_token(ChatComposerToken::Badge(ChatComposerTokenBadge {
                        value: text.into(),
                        label: count.into(),
                        icon: None,
                        variant: None,
                    }));
                } else {
                    field.insert_text(text);
                }
            };
            if let Some(handler) = props.on_paste.get_untracked() {
                let text = paste.text.clone();
                spawn(async move {
                    if handler.call((paste, text)).await != Ok(Some(true)) {
                        apply();
                    }
                });
            } else {
                apply();
            }
        })
        .on_file_drop(move |e: &FileDropEvent| {
            if disabled.get_untracked() {
                return;
            }
            let mut files: Vec<_> = e
                .files
                .iter()
                .map(|f| ChatInputFile {
                    name: f.name.clone().into(),
                    r#type: f.mime.clone().into(),
                    size: f.len as f64,
                    bytes: Some(f.data.as_ref().to_vec()),
                    uri: None,
                })
                .collect();
            files.extend(
                e.uris
                    .iter()
                    .enumerate()
                    .map(|(n, u)| uri_file(u, e.mime_types.get(n).map_or("", String::as_str))),
            );
            if !files.is_empty() {
                cx.emit(ChatComposerInputEvent::Files(files));
            }
        });
    view()
        .relative()
        .min_w(px(0.))
        .style_with(|s| theme::transition_colors(s, theme::MotionSpec::FAST))
        .child(input)
        .child(dynamic(move || {
            let text = value.get();
            let host = cx.__host();
            api.badges
                .get()
                .into_iter()
                .filter(|(_, token)| text.contains(token.value().as_ref()))
                .map(|(id, token)| {
                    let scope = format!("badge:{id}");
                    chat_composer_token_element()
                        .key(id)
                        .token(token.with_host_scope(host, scope))
                })
                .collect::<Vec<_>>()
        }))
        .child(when(
            move || mention_presence.rendered.get(),
            move || {
                cleanup(move || {
                    last_menu.replace(None);
                });
                let closing = super::anchored_overlay::presence_closing(
                    mention_presence,
                    move || mention_open.get(),
                );
                super::anchored_overlay::AnchoredOverlay::new(
                    super::anchored_overlay::AnchorSource::Node(field),
                    closing,
                )
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(4.))
                .margin(px(8.))
                .build()
                .on_press_outside(move |_: &Point<Points>| {
                    dismissed.set(query.get());
                })
                .on_cancel(move || {
                    dismissed.set(query.get());
                })
                .child(super::table::layer_content(move || {
                    let menu_label = move || {
                        active
                            .get()
                            .and_then(|q| triggers.get().get(q.index).map(|t| t.menu_label()))
                            .or_else(|| last_menu.with(|m| m.as_ref().map(|(t, _, _)| t.menu_label())))
                            .unwrap_or_default()
                    };
                    view()
                    .element_ref(&menu_ref)
                    .role(AccessibilityRole::Listbox)
                    .label(menu_label)
                    .min_w(px(220.))
                    .max_w(px(320.))
                    .max_h(px(320.))
                    .overflow_hidden()
                    .rounded(theme::radius_container())
                    .border_1()
                    .border_color(theme::portal_border())
                    .bg(theme::surface())
                    .text_color(theme::portal_foreground())
                    .shadow_lg()
                    .p(px(4.))
                    .gap(px(2.))
                    .style_with(move |s| {
                        theme::layer_enter_style(
                            s,
                            mention_presence.entered.get(),
                            theme::LayerMotionPlacement::Below,
                            super::field::effective_rtl(),
                        )
                    })
                    .child(dynamic(move || {
                        let (trigger, items, is_loading) = if let Some(q) = active.get() {
                            let Some(trigger) = triggers.get().get(q.index).cloned() else {
                                option_refs.set(Vec::new());
                                return view().into_element();
                            };
                            let items = results.get();
                            let is_loading = loading.get();
                            last_menu.replace(Some((trigger.clone(), items.clone(), is_loading)));
                            (trigger, items, is_loading)
                        } else if let Some(prev) = last_menu.with(|m| m.clone()) {
                            prev
                        } else {
                            option_refs.set(Vec::new());
                            return view().into_element();
                        };
                        let mut content = view().gap(px(2.));
                        if is_loading {
                            content = content.child(
                                view().px(px(8.)).py(px(6.)).child(text(
                                    trigger
                                        .loading_text
                                        .unwrap_or_else(|| words("Loading…", "加载中…").into()),
                                )),
                            );
                        } else if items.is_empty() {
                            content = content.child(
                                view().px(px(8.)).py(px(6.)).child(
                                    trigger
                                        .empty_search_text
                                        .unwrap_or_else(|| words("No results", "无结果").into())
                                        .render(cx.__host(), "emptySearchText"),
                                ),
                            );
                        }
                        let refs: Vec<_> = (0..items.len()).map(|_| element_ref()).collect();
                        option_refs.set(refs.clone());
                        for (i, item) in items.into_iter().enumerate() {
                            let row = item
                                .element
                                .clone()
                                .map(|e| e.render(cx.__host(), format!("item:{}", item.id)))
                                .or_else(|| {
                                    trigger.render_item.as_ref().map(|r| {
                                        r.render(
                                            cx.__host(),
                                            format!("item:{}", item.id),
                                            item.clone(),
                                        )
                                    })
                                })
                                .unwrap_or_else(|| text(item.label.clone()).into_element());
                            let option = view()
                                .element_ref(&refs[i])
                                .role(AccessibilityRole::Option)
                                .label(item.label.clone())
                                .accessibility_state(move || AccessibilityState {
                                    selected: highlight.get() == i,
                                    ..Default::default()
                                })
                                .px(px(8.))
                                .py(px(6.))
                                .min_h(px(28.))
                                .rounded(theme::radius_element())
                                .gap(px(2.))
                                .style_when(move || highlight.get() == i, |s| {
                                    s.bg(super::field::muted_surface())
                                })
                                .hover(|s| s.bg(theme::button_hover(AdaptiveColor::TRANSPARENT)))
                                .child(row);
                            let option = interaction::non_focusable_option_press(
                                option,
                                || false,
                                move |_: &PressEvent| choose(item.clone()),
                            );
                            content = content.child(option);
                        }
                        content.into_element()
                    }))
                }))
            },
        ))
}
fn uri_file(uri: &str, mime: &str) -> ChatInputFile {
    ChatInputFile {
        name: uri.rsplit('/').next().unwrap_or(uri).to_owned().into(),
        r#type: mime.to_owned().into(),
        size: 0.,
        bytes: None,
        uri: Some(uri.to_owned().into()),
    }
}
