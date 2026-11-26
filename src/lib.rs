//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::button::{Button, ButtonElement, ButtonElevation, ButtonSize, ButtonVariant};
pub use components::chat_tool_calls::{
    ChatToolCall, ChatToolCallStatus, ChatToolCalls, ChatToolCallsElement,
};
pub use components::checkbox::{Checkbox, CheckboxElement, CheckboxSize};
pub use components::dialog::{Dialog, DialogElement};
pub use components::popover::{
    Popover, PopoverElement, PopoverEvent, PopoverProps, PopoverReason, popover,
};
pub use components::scrollable_area::{
    ScrollableArea, ScrollableAreaAxis, ScrollableAreaElement, ScrollableAreaRole,
};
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

/// A named viewport for native scrolling. Constrain it along its scroll axis.
pub fn scrollable_area<M>(label: impl IntoProp<SharedString, M>) -> ScrollableAreaElement {
    components::scrollable_area::scrollable_area().label(label)
}

#[native_module("astryx-nsh")]
fn native(registry: &mut Registry) {
    registry
        .register::<Button>()
        .register::<ChatToolCalls>()
        .register::<Checkbox>()
        .register::<Dialog>()
        .register::<Popover>()
        .register::<ScrollableArea>();
}
