//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::button::{Button, ButtonElement, ButtonElevation, ButtonSize, ButtonVariant};
pub use components::chat_tool_calls::{
    ChatToolCall, ChatToolCallStatus, ChatToolCalls, ChatToolCallsElement,
};
pub use components::checkbox::{Checkbox, CheckboxElement, CheckboxSize};
pub use components::dialog::{Dialog, DialogElement};
use nsh_core::{element::IntoProp, prelude::*};

/// A labeled button, secondary and medium by default.
pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    components::button::button().label(label)
}

/// A checkbox whose checked value belongs to the application.
pub fn checkbox<M>(label: impl IntoProp<SharedString, M>) -> CheckboxElement {
    components::checkbox::checkbox().label(label)
}

/// A modal dialog. Set open and handle dismiss in the owner.
pub fn dialog<M>(title: impl IntoProp<SharedString, M>) -> DialogElement {
    components::dialog::dialog().title(title)
}

/// Tool activity for an assistant message, in caller order.
pub fn chat_tool_calls<M>(calls: impl IntoProp<Vec<ChatToolCall>, M>) -> ChatToolCallsElement {
    components::chat_tool_calls::chat_tool_calls().calls(calls)
}

#[native_module("astryx-nsh")]
fn native(registry: &mut Registry) {
    registry
        .register::<Button>()
        .register::<ChatToolCalls>()
        .register::<Checkbox>()
        .register::<Dialog>();
}
