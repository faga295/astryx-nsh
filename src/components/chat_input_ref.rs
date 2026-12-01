use super::{
    chat_composer_input::ChatComposerInputHandle,
    chat_tokens::ChatComposerToken,
    node_content::{RetainedJsValue, retain_js_value},
};
use crate::CallbackProp;
use nsh_core::{
    element::{Class, JsHost, JsIn, JsKind, JsOwned, PropError, Ret, TsTypes},
    prelude::*,
};

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::poll_fn,
    rc::Rc,
    task::{Poll, Waker},
};

// JS class methods run outside the reactive graph. Keep synchronous reads in a
// snapshot and deliver edits to the mounted input on its owner's executor.
enum Command {
    Focus,
    Text(String),
    Token(String, ChatComposerToken),
    Expand(String),
}
#[derive(Default)]
struct Mailbox {
    value: RefCell<SharedString>,
    enabled: Cell<bool>,
    serial: Cell<usize>,
    commands: RefCell<VecDeque<Command>>,
    wake: RefCell<Option<Waker>>,
}
impl Mailbox {
    fn send(&self, command: Command) {
        if self.enabled.get() {
            self.commands.borrow_mut().push_back(command);
            if let Some(w) = self.wake.take() {
                w.wake();
            }
        }
    }
}
/// The stable control passed to a callback ref or stored in its current field.
#[class(interface)]
pub struct ChatEditorControl {
    mailbox: Rc<Mailbox>,
}
impl ChatEditorControl {
    pub(crate) fn mounted(editor: ChatComposerInputHandle) -> Instance<Self> {
        let mailbox = Rc::new(Mailbox::default());
        let snapshot = mailbox.clone();
        effect(move || {
            snapshot.value.replace(editor.value.get());
            snapshot.enabled.set(!editor.disabled.get());
        });
        let receiver = mailbox.clone();
        spawn(async move {
            loop {
                let command = poll_fn(|cx| {
                    if let Some(command) = receiver.commands.borrow_mut().pop_front() {
                        Poll::Ready(command)
                    } else {
                        receiver.wake.replace(Some(cx.waker().clone()));
                        Poll::Pending
                    }
                })
                .await;
                match command {
                    Command::Focus => editor.focus(),
                    Command::Text(text) => editor.insert_text(text),
                    Command::Token(id, token) => editor.insert_identified_token(id, token),
                    Command::Expand(id) => editor.expand_token(id),
                }
            }
        });
        let closed = mailbox.clone();
        cleanup(move || {
            closed.enabled.set(false);
            closed.commands.borrow_mut().clear();
            closed.wake.take();
        });
        Instance::new(Self { mailbox })
    }
}
#[class]
impl ChatEditorControl {
    /// Focus the editable input.
    pub fn focus(&self) {
        self.mailbox.send(Command::Focus);
    }
    /// Read the serialized message, including token values.
    pub fn get_value(&self) -> SharedString {
        self.mailbox.value.borrow().clone()
    }
    /// Replace the selected range with text.
    pub fn insert_text(&self, text: String) {
        self.mailbox.send(Command::Text(text));
    }
    /// Insert a token and return its identity for later expansion.
    pub fn insert_token(&self, token: ChatComposerToken) -> Option<String> {
        if !self.mailbox.enabled.get() || token.value().is_empty() {
            return None;
        }
        let next = self.mailbox.serial.get() + 1;
        self.mailbox.serial.set(next);
        let id = format!("handle-token-{next}");
        self.mailbox.send(Command::Token(id.clone(), token));
        Some(id)
    }
    /// Keep a token's serialized text and remove its badge.
    pub fn expand_token(&self, id: String) {
        self.mailbox.send(Command::Expand(id));
    }
}

#[derive(Clone)]
struct RefUpdate {
    target: Option<RetainedJsValue>,
    control: Option<Instance<ChatEditorControl>>,
}
impl JsValue for RefUpdate {
    fn ts_type(t: &mut TsTypes) -> String {
        format!("{} | null", t.class(ChatEditorControl::DEF))
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Err(v.expected("an editor ref update"))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let control = match &self.control {
            Some(c) => c.clone().into_js(h)?,
            None => JsOwned::new(h, h.null()),
        };
        if let Some(target) = &self.target {
            let object = target.to_js(h)?;
            h.set_field(object.get().raw(), "current", control.into_raw())?;
            Ok(JsOwned::new(h, h.undefined()))
        } else {
            Ok(control)
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ChatInputHandleRef {
    target: Option<RetainedJsValue>,
    handler: CallbackProp<RefUpdate>,
}
impl JsValue for ChatInputHandleRef {
    fn ts_type(t: &mut TsTypes) -> String {
        let handle = t.class(ChatEditorControl::DEF);
        t.declare("ChatComposerInputHandle", move |_| {
            format!("export type ChatComposerInputHandle = {handle};")
        });
        "((handle: ChatComposerInputHandle | null) => void) | { current: ChatComposerInputHandle | null }".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.kind() {
            JsKind::Function => Ok(Self {
                target: None,
                handler: CallbackProp::from_js(v)?,
            }),
            JsKind::Object => {
                let target = retain_js_value(v)?;
                let dispatch = JsOwned::new(v.host(), v.host().new_function(Box::new(|| {}))?);
                Ok(Self {
                    target: Some(target),
                    handler: CallbackProp::from_js(dispatch.get())?,
                })
            }
            _ => Err(v.expected("a callback or mutable ref object")),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        if let Some(t) = &self.target {
            t.to_js(h)
        } else {
            self.handler.to_js(h)
        }
    }
}
impl ChatInputHandleRef {
    pub(crate) fn attach(&self, editor: Option<ChatComposerInputHandle>) {
        let update = RefUpdate {
            target: self.target.clone(),
            control: editor.map(ChatEditorControl::mounted),
        };
        let request = self.handler.call(update);
        spawn(async move {
            let _ = request.await;
        });
    }
}
