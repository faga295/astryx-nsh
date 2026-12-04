use super::{
    chat_composer_input::ChatComposerInputHandle, chat_tokens::ChatComposerToken,
    control_ref::ControlRef,
};

use nsh_core::{
    element::{Class, JsHost, JsIn, JsOwned, PropError, TsTypes},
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

#[derive(Clone, Debug, PartialEq)]
pub struct ChatInputHandleRef(ControlRef<ChatEditorControl>);
impl JsValue for ChatInputHandleRef {
    fn ts_type(t: &mut TsTypes) -> String {
        let handle = t.class(ChatEditorControl::DEF);
        t.declare("ChatComposerInputHandle", move |_| {
            format!("export type ChatComposerInputHandle = {handle};")
        });
        "((handle: ChatComposerInputHandle | null) => void) | { current: ChatComposerInputHandle | null }".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self(ControlRef::from_js(v)?))
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(h)
    }
}
impl ChatInputHandleRef {
    pub(crate) fn attach(&self, editor: Option<ChatComposerInputHandle>) {
        self.0.attach(editor.map(ChatEditorControl::mounted));
    }
}
