use super::{CommandPaletteItemMouseEvent, Palette, local};
use crate::{NodeContent, components::interaction, theme};
use nsh_core::{AccessibilityState, LineHeight, prelude::*};

pub(super) fn list_surface(label: Prop<Option<SharedString>>, palette: Option<Palette>) -> Scroll {
    let has_options = move || palette.is_none_or(|p| p.rows.with(|rows| !rows.is_empty()));
    scroll()
        .min_h(px(0.))
        .p(px(4.))
        .gap(px(2.))
        .role(move || {
            if has_options() {
                AccessibilityRole::Listbox
            } else {
                AccessibilityRole::None
            }
        })
        .optional_label(move || {
            has_options().then(|| {
                label
                    .get()
                    .unwrap_or_else(|| local("Commands", "命令").into())
            })
        })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteListProps {
    /// Accessible listbox name, defaulting to Commands.
    pub label: Prop<Option<SharedString>>,
    pub children: Prop<NodeContent>,
}
/// A scrollable list of commands, including caller-defined groups and items.
#[component]
pub fn CommandPaletteList(props: CommandPaletteListProps, cx: Scope<NoEvent>) -> impl IntoElement {
    list_surface(props.label, use_context::<Palette>()).child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

pub(super) fn option_surface(
    selected: impl Fn() -> bool + Copy + 'static,
    highlighted: impl Fn() -> bool + Copy + 'static,
    disabled: Prop<bool>,
) -> View {
    let base_fill = move || {
        if selected() {
            theme::adaptive("astryx-accent-muted", theme::neutral())
        } else if highlighted() {
            theme::button_hover(interaction::transparent_fill())
        } else {
            interaction::transparent_fill()
        }
    };
    interaction::interactive_cursor(
        view()
            .role(AccessibilityRole::Option)
            .focusable(false)
            .text_color(theme::foreground)
            .flex_row()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .rounded(theme::radius_inner)
            .disabled(disabled)
            .accessibility_state(move || AccessibilityState {
                selected: selected(),
                ..Default::default()
            })
            .bg(base_fill)
            .hover(move |s| {
                s.bg(move || {
                    if disabled.get() {
                        base_fill()
                    } else if selected() {
                        theme::button_hover(base_fill())
                    } else {
                        theme::button_hover(interaction::transparent_fill())
                    }
                })
            })
            .active(move |s| {
                s.bg(move || {
                    if disabled.get() {
                        base_fill()
                    } else {
                        theme::button_pressed(base_fill())
                    }
                })
            })
            .opacity(move || if disabled.get() { 0.5_f32 } else { 1. }),
        move || !disabled.get(),
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteItemProps {
    pub value: Prop<SharedString>,
    /// Accessible name of the option. Without an override, its content supplies the name.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Caller-supplied Native Shell classes on the option itself.
    pub class_name: Prop<Option<SharedString>>,
    /// Called when the pointer enters the option, with its coordinates and modifiers.
    pub on_mouse_enter: Prop<Option<crate::CallbackProp<CommandPaletteItemMouseEvent>>>,
    /// Called before selection. Calling preventDefault skips the selection.
    pub on_click: Prop<Option<crate::ButtonClickHandler>>,
    pub is_highlighted: Prop<Option<bool>>,
    pub is_selected: Prop<Option<bool>>,
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    pub children: Prop<NodeContent>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum CommandPaletteItemEvent {
    #[args(event)]
    Select(SharedString),
}
/// An option with pointer activation. Selection and highlight can be controlled independently.
#[component]
pub fn CommandPaletteItem(
    props: CommandPaletteItemProps,
    cx: Scope<CommandPaletteItemEvent>,
) -> impl IntoElement {
    let palette = use_context::<Palette>();
    let index = computed(move || {
        palette.and_then(|p| {
            p.rows
                .with(|items| items.iter().position(|item| item.id == props.value.get()))
        })
    });
    let highlighted = move || {
        props.is_highlighted.get().unwrap_or_else(|| {
            palette.is_some_and(|p| index.get().is_some() && index.get() == p.active.get())
        })
    };
    let selected = move || {
        props
            .is_selected
            .get()
            .unwrap_or_else(|| palette.is_some_and(|p| p.selected() == props.value.get()))
    };
    let node = element_ref();
    if palette.is_none() {
        let inline_dialog = crate::components::dialog::inline_context();
        let first = std::cell::Cell::new(true);
        effect(move || {
            let skip_initial =
                first.replace(false) && inline_dialog.is_some_and(|inline| inline.get());
            if highlighted() && !skip_initial {
                after_answer(move || {
                    if highlighted() {
                        super::super::collection_focus::reveal(node);
                    }
                });
            }
        });
    }
    interaction::non_focusable_option_press(
        option_surface(selected, highlighted, props.is_disabled)
            .optional_label(props.accessibility_label)
            .app_class(props.class_name)
            .element_ref(&node),
        move || props.is_disabled.get(),
        move |press: &PressEvent| {
            let value = props.value.get_untracked();
            let select = move || {
                cx.emit(CommandPaletteItemEvent::Select(value.clone()));
                if let Some(p) = palette {
                    p.set_value(value);
                    p.close();
                }
            };
            if let Some(handler) = props.on_click.get_untracked() {
                let event = crate::ButtonClickEvent::new(*press);
                let dispatch = event.dispatch_to(&handler);
                spawn(async move {
                    if dispatch.await.is_ok() && !event.action_prevented() {
                        select();
                    }
                });
            } else {
                select();
            }
        },
    )
    .on_mouse_enter(move |mouse: &MouseEvent| {
        if let Some(notify) = props.on_mouse_enter.get_untracked() {
            let call = notify.call(CommandPaletteItemMouseEvent {
                mouse: *mouse,
                current_target: cx.__host(),
            });
            spawn(async move {
                let _ = call.await;
            });
        }
    })
    .child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

pub(super) fn empty_surface() -> View {
    view()
        .min_w(px(0.))
        .items_center()
        .justify_center()
        .py(px(32.))
        .px(px(16.))
        .text_size(px(12.))
        .line_height(LineHeight::Multiple(20. / 12.))
        .text_color(theme::secondary_foreground)
        .text_center()
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteEmptyProps {
    pub children: Prop<NodeContent>,
}
/// A centered result message, which may contain actions when the palette has no options.
#[component]
pub fn CommandPaletteEmpty(
    props: CommandPaletteEmptyProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    empty_surface().child(dynamic(move || {
        props.children.get().render(cx.__host(), "children")
    }))
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct CommandPaletteFooterProps {
    pub children: Prop<Option<NodeContent>>,
}
/// Keyboard hints for navigation, selection and dismissal, or a caller-supplied footer.
#[component]
pub fn CommandPaletteFooter(
    props: CommandPaletteFooterProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(16.))
        .px(px(16.))
        .py(px(8.))
        .flex_shrink_0()
        .text_size(px(12.))
        .line_height(LineHeight::Multiple(20. / 12.))
        .text_color(theme::secondary_foreground)
        .child(dynamic(move || {
            if let Some(content) = props.children.get() {
                return content.render(cx.__host(), "children");
            }
            let hint = || view().flex_row().items_center().gap(px(4.));
            view()
                .flex_row()
                .flex_wrap()
                .gap(px(16.))
                .children([
                    hint()
                        .child(crate::kbd().keys("up"))
                        .child(crate::kbd().keys("down"))
                        .child(text(move || local("Navigate", "导航"))),
                    hint()
                        .child(crate::kbd().keys("enter"))
                        .child(text(move || local("Select", "选择"))),
                    hint()
                        .child(crate::kbd().keys("escape"))
                        .child(text(move || local("Close", "关闭"))),
                ])
                .into_element()
        }))
}
