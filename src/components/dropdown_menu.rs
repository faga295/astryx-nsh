use crate::{button, theme};
use nsh_base::{MenuEvent, OpenChangeReason, menu, menu_item, menu_separator, submenu};
use nsh_core::{
    element::{KeyOptions, Style, StyleRefinement},
    keymap::When,
    prelude::*,
};

/// Props for an action menu opened by a button.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Visible and accessible label of the button that opens the menu.
    pub label: Prop<SharedString>,
    /// Prevent the trigger from opening the menu.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Visibility owned by the caller. Omit to use the component's state.
    pub open: Prop<Option<bool>>,
    /// Initial visibility when the caller does not own it.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Preferred side of the trigger. The popup can flip to fit.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along the trigger.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Menu rows, dividers, and submenus.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Visibility requests from the trigger, menu or keyboard.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Set `open` to accept a request when visibility is controlled.
    /// Leaving with Tab reports the `focus` reason.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// An Astryx Neutral action menu using NSH's native menu interaction.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let own_open = signal(props.default_open.get_untracked());
    let open = move || props.open.get().unwrap_or_else(|| own_open.get());
    let request = move |next, reason| {
        if props.open.get_untracked().is_none() {
            own_open.set(next);
        }
        cx.emit(DropdownMenuEvent::OpenChange(next, reason));
    };

    let root = element_ref();
    let focused = signal(false);
    root.on_focus_in(move || focused.set(true));
    root.on_focus_out(move || focused.set(false));
    effect(move || {
        if open() && focused.get() {
            for key in ["tab", "shift+tab"] {
                // Let the host continue its normal focus traversal after closing.
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::Always,
                        pass_through: true,
                        ..KeyOptions::default()
                    },
                    move |_| request(false, OpenChangeReason::Focus),
                );
            }
        }
    });

    view().element_ref(&root).child(
        menu()
            .trigger(
                button(props.label)
                    .is_disabled(props.disabled)
                    .end_content(text("⌄")),
            )
            .open(move || Some(open()))
            .placement(props.placement)
            .align(props.align)
            .offset(px(6.0))
            .margin(px(8.0))
            .popup_style(|style| {
                style
                    .min_w(px(168.0))
                    .max_w(relative(1.0))
                    .p(px(4.0))
                    .rounded(px(12.0))
                    .border(px(1.0))
                    .border_color(theme::border)
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .shadow_lg()
            })
            .backdrop_style(|style| style.bg(AdaptiveColor::rgb(0, 0).opacity(0.45)))
            .on_open_change(move |event: &MenuEvent| {
                if let MenuEvent::OpenChange(next, reason) = event {
                    request(*next, *reason);
                }
            })
            .child(props.children),
    )
}

/// The visual priority of a menu action.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

/// Props for an action or a checkable setting in the menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuItemProps {
    /// Visible label, accessible name and keyboard search text.
    pub label: Prop<SharedString>,
    /// Optional explanation beneath the label.
    pub description: Prop<Option<SharedString>>,
    /// Dim the action and prevent selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// If supplied, expose a checkbox menu item with a caller-owned value.
    pub checked: Prop<Option<bool>>,
    /// Choose the default or destructive color.
    #[prop(default)]
    pub variant: Prop<DropdownMenuItemVariant>,
    /// Whether choosing the item closes the menu.
    #[prop(default = true)]
    pub close_on_select: Prop<bool>,
}

/// Selection of an enabled action.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// An enabled row was activated by a pointer or the keyboard.
    Select,
}

fn row_style(style: StyleRefinement) -> StyleRefinement {
    style
        .flex_row()
        .items_center()
        .min_h(px(32.0))
        .gap(px(8.0))
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(6.0))
        .text_size(px(14.0))
}

/// An action or checkable row. The caller handles its selected action.
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    let color = move || {
        if props.disabled.get() {
            theme::text_disabled()
        } else {
            match props.variant.get() {
                DropdownMenuItemVariant::Default => theme::foreground(),
                DropdownMenuItemVariant::Destructive => theme::danger(),
            }
        }
    };
    menu_item()
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_description(props.description)
        .disabled(props.disabled)
        .checked(props.checked)
        .indicator_style(|style| style.w(px(16.0)).items_center())
        .close_on_select(props.close_on_select)
        .inline_style(move || {
            Style::from(row_style(StyleRefinement::default()).text_color(color()))
        })
        .hover(|style| style.bg(theme::neutral))
        .focus(|style| style.bg(theme::neutral))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(theme::focus))
        .on_select(move || cx.emit(DropdownMenuItemEvent::Select))
        .child(view().min_w(px(0.0)).child(text(props.label)).child(when(
            move || props.description.get().is_some(),
            move || text(move || props.description.get().unwrap_or_default()).text_size(px(12.0)),
        )))
}

/// A visual separator between adjacent sets of actions.
#[component]
pub fn DropdownMenuDivider() -> impl IntoElement {
    menu_separator()
        .h(px(1.0))
        .my(px(4.0))
        .mx(px(4.0))
        .bg(theme::border)
}

/// Props for a row that opens a nested menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubMenuProps {
    /// Visible label and accessible name of the row.
    pub label: Prop<SharedString>,
    /// Dim the row and prevent opening it.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Actions in the nested menu.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// A submenu that opens beside its row on desktop.
#[component]
pub fn DropdownMenuSubMenu(props: DropdownMenuSubMenuProps) -> impl IntoElement {
    let row = view()
        .inline_style(Style::from(row_style(StyleRefinement::default())))
        .justify_between()
        .disabled(props.disabled)
        .label(props.label)
        .hover(|style| style.bg(theme::neutral))
        .focus(|style| style.bg(theme::neutral))
        .focus_visible(|style| style.outline(px(2.0)).outline_color(theme::focus))
        .disabled_style(|style| style.text_color(theme::text_disabled))
        .child(text(props.label))
        .child(text("›").accessibility_elements_hidden(true));
    submenu()
        .disabled(props.disabled)
        .offset(px(4.0))
        .trigger(row)
        .child(props.children)
}
