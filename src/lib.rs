//! Astryx Neutral for Rust and NSH TSX.
mod components;
pub mod theme;

pub use components::banner::{
    Banner, BannerContainer, BannerElement, BannerEvent, BannerProps, BannerStatus,
};
pub use components::button::{Button, ButtonElement, ButtonElevation, ButtonSize, ButtonVariant};
pub use components::chat_tool_calls::{
    ChatToolCallItem, ChatToolCallStatus, ChatToolCalls, ChatToolCallsElement, ChatToolCallsEvent,
    ChatToolCallsProps,
};
pub use components::checkbox::{
    Checkbox, CheckboxElement, CheckboxEvent, CheckboxInput, CheckboxInputApi,
    CheckboxInputElement, CheckboxInputProps, CheckboxProps, CheckboxSize,
};
pub use components::checkbox_types::*;
pub use components::dialog::{Dialog, DialogElement};
pub use components::dropdown_menu::{
    DropdownMenu, DropdownMenuDivider, DropdownMenuDividerElement, DropdownMenuElement,
    DropdownMenuEvent, DropdownMenuItem, DropdownMenuItemElement, DropdownMenuItemEvent,
    DropdownMenuItemProps, DropdownMenuItemVariant, DropdownMenuProps, DropdownMenuSubMenu,
    DropdownMenuSubMenuElement, DropdownMenuSubMenuProps, dropdown_menu, dropdown_menu_divider,
    dropdown_menu_item, dropdown_menu_sub_menu,
};
pub use components::empty_state::{EmptyState, EmptyStateElement, EmptyStateProps};
pub use components::list::{
    List, ListDensity, ListEdge, ListElement, ListItem, ListItemAlign, ListItemElement, ListStyle,
};
pub use components::markdown::{
    Markdown, MarkdownAutolink, MarkdownContentAlign, MarkdownDensity, MarkdownElement,
};
pub use components::popover::{
    Popover, PopoverElement, PopoverEvent, PopoverProps, PopoverReason, popover,
};
pub use components::resize_handle::{
    ResizeHandle, ResizeHandleElement, ResizeHandleEvent, ResizeHandleProps,
};
pub use components::scrollable_area::{
    ScrollableArea, ScrollableAreaAxis, ScrollableAreaElement, ScrollableAreaRole,
};
pub use components::stack::{
    SpacingStep, Stack, StackAlignment, StackCrossAlignment, StackDirection, StackElement,
    StackItem, StackItemElement, StackItemProps, StackItemSize, StackMainAlignment, StackProps,
    StackTag, StackWrap, stack, stack_item,
};
pub use components::text::{
    Text, TextAs, TextColor, TextDisplay, TextElement, TextJustify, TextProps, TextSize,
    TextTruncateTooltip, TextType, TextWeight, TextWrap,
};
/// The Rust name used before the item type adopted the upstream name.
pub type ChatToolCall = ChatToolCallItem;

use nsh_core::{element::IntoProp, prelude::*};

/// A persistent notice with a required title and status.
pub fn banner<M>(title: impl IntoProp<SharedString, M>, status: BannerStatus) -> BannerElement {
    components::banner::banner().title(title).status(status)
}

/// A labeled button, secondary and medium by default.
pub fn button<M>(label: impl IntoProp<SharedString, M>) -> ButtonElement {
    components::button::button().label(label)
}

/// A checkbox whose checked value belongs to the application.
pub fn checkbox<M>(label: impl IntoProp<SharedString, M>) -> CheckboxElement {
    components::checkbox::checkbox().label(label)
}

/// A controlled checkbox using the upstream value and callback contract.
pub fn checkbox_input<M>(label: impl IntoProp<SharedString, M>) -> CheckboxInputElement {
    components::checkbox::checkbox_input().label(label)
}

/// A modal dialog. Set open and handle dismiss in the owner.
pub fn dialog<M>(title: impl IntoProp<SharedString, M>) -> DialogElement {
    components::dialog::dialog().title(title)
}

/// Tool activity for an assistant message, in caller order.
pub fn chat_tool_calls<M>(calls: impl IntoProp<Vec<ChatToolCallItem>, M>) -> ChatToolCallsElement {
    components::chat_tool_calls::chat_tool_calls().calls(calls)
}

/// An empty content area with a heading and optional description, icon and actions.
pub fn empty_state<M>(title: impl IntoProp<SharedString, M>) -> EmptyStateElement {
    components::empty_state::empty_state().title(title)
}

/// A vertical collection of ListItems.
pub fn list() -> ListElement {
    components::list::list()
}

/// A labeled row for a List.
pub fn list_item<M>(label: impl IntoProp<SharedString, M>) -> ListItemElement {
    components::list::list_item().label(label)
}

/// A labeled resize grip. Set its size and bounds and apply each resize request.
pub fn resize_handle<M>(label: impl IntoProp<SharedString, M>) -> ResizeHandleElement {
    components::resize_handle::resize_handle().label(label)
}

/// A named viewport for native scrolling. Constrain it along its scroll axis.
pub fn scrollable_area<M>(label: impl IntoProp<SharedString, M>) -> ScrollableAreaElement {
    components::scrollable_area::scrollable_area().label(label)
}

/// Render Markdown from a string or reactive source.
pub fn markdown<M>(source: impl IntoProp<SharedString, M>) -> MarkdownElement {
    components::markdown::markdown().source(source)
}

/// Themed static text.
pub fn text<M>(content: impl IntoProp<SharedString, M>) -> TextElement {
    components::text::text().content(content)
}

#[native_module("astryx-nsh")]
fn native(registry: &mut Registry) {
    register_checkbox_types(registry);
    registry
        .register::<Banner>()
        .register::<Button>()
        .register::<ChatToolCalls>()
        .register::<Checkbox>()
        .register::<CheckboxInput>()
        .register::<Dialog>()
        .register::<DropdownMenu>()
        .register::<DropdownMenuDivider>()
        .register::<DropdownMenuItem>()
        .register::<DropdownMenuSubMenu>()
        .register::<EmptyState>()
        .register::<List>()
        .register::<ListItem>()
        .register::<Markdown>()
        .register::<Popover>()
        .register::<ResizeHandle>()
        .register::<ScrollableArea>()
        .register::<Stack>()
        .register::<StackItem>()
        .register::<Text>();
}
