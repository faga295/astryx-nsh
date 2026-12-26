//! Context menu opened on secondary click, long press, or keyboard context-menu invocation.
use super::{
    dropdown_menu::{
        DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement, DropdownMenuCheckboxItemEvent,
        DropdownMenuCheckboxItemProps, DropdownMenuDivider, DropdownMenuDividerElement,
        DropdownMenuGroup, DropdownMenuGroupElement, DropdownMenuGroupProps, DropdownMenuItem,
        DropdownMenuItemElement, DropdownMenuItemEvent, DropdownMenuItemProps, DropdownMenuOption,
        DropdownMenuPresentation, DropdownMenuRadioGroup, DropdownMenuRadioGroupElement,
        DropdownMenuRadioGroupEvent, DropdownMenuRadioGroupProps, DropdownMenuRadioItem,
        DropdownMenuRadioItemElement, DropdownMenuRadioItemProps, DropdownMenuSubMenu,
        DropdownMenuSubMenuElement, DropdownMenuSubMenuEvent, DropdownMenuSubMenuProps,
        MenuOpening, MenuSizeContext, menu_surface_style, render_menu_options,
    },
    field::{effective_rtl, local},
    menu_surface::{MenuSurfaceContext, MenuSurfaceOptions, render_menu_surface},
    node_content::NodeContent,
};
use crate::{FieldSize, theme};
use nsh_core::{
    element::{Style, StyleRefinement},
    prelude::*,
};
use std::rc::Rc;

pub use super::dropdown_menu::{
    dropdown_menu_checkbox_item as context_menu_checkbox_item,
    dropdown_menu_divider as context_menu_divider,
    dropdown_menu_group as context_menu_group,
    dropdown_menu_item as context_menu_item,
    dropdown_menu_radio_group as context_menu_radio_group,
    dropdown_menu_radio_item as context_menu_radio_item,
    dropdown_menu_sub_menu as context_menu_sub_menu,
};

pub type ContextMenuItem = DropdownMenuItem;
pub type ContextMenuItemProps = DropdownMenuItemProps;
pub type ContextMenuItemElement = DropdownMenuItemElement;
pub type ContextMenuItemEvent = DropdownMenuItemEvent;
pub type ContextMenuDivider = DropdownMenuDivider;
pub type ContextMenuDividerElement = DropdownMenuDividerElement;
pub type ContextMenuGroup = DropdownMenuGroup;
pub type ContextMenuGroupProps = DropdownMenuGroupProps;
pub type ContextMenuGroupElement = DropdownMenuGroupElement;
pub type ContextMenuCheckboxItem = DropdownMenuCheckboxItem;
pub type ContextMenuCheckboxItemProps = DropdownMenuCheckboxItemProps;
pub type ContextMenuCheckboxItemElement = DropdownMenuCheckboxItemElement;
pub type ContextMenuCheckboxItemEvent = DropdownMenuCheckboxItemEvent;
pub type ContextMenuRadioGroup = DropdownMenuRadioGroup;
pub type ContextMenuRadioGroupProps = DropdownMenuRadioGroupProps;
pub type ContextMenuRadioGroupElement = DropdownMenuRadioGroupElement;
pub type ContextMenuRadioGroupEvent = DropdownMenuRadioGroupEvent;
pub type ContextMenuRadioItem = DropdownMenuRadioItem;
pub type ContextMenuRadioItemProps = DropdownMenuRadioItemProps;
pub type ContextMenuRadioItemElement = DropdownMenuRadioItemElement;
pub type ContextMenuSubMenu = DropdownMenuSubMenu;
pub type ContextMenuSubMenuProps = DropdownMenuSubMenuProps;
pub type ContextMenuSubMenuElement = DropdownMenuSubMenuElement;
pub type ContextMenuSubMenuEvent = DropdownMenuSubMenuEvent;

pub type ContextMenuItemData = DropdownMenuOption;
pub type ContextMenuDividerData = DropdownMenuOption;
pub type ContextMenuSection = DropdownMenuOption;
pub type ContextMenuOption = DropdownMenuOption;
pub type MenuPresentation = DropdownMenuPresentation;

/// Element wrapper shape for the right-click target.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContextMenuTriggerAs {
    #[default]
    Div,
    Span,
}

/// Props for a context menu anchored at the pointer or trigger edge.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContextMenuProps {
    /// Target area whose secondary-click or long-press opens the menu.
    pub children: Prop<NodeContent>,
    /// Data-driven menu entries.
    pub items: Prop<Option<Vec<DropdownMenuOption>>>,
    /// Compound menu children (takes precedence when provided).
    pub menu_content: Prop<Option<NodeContent>>,
    /// Block (`div`) or inline (`span`) trigger wrapper.
    #[prop(default)]
    pub trigger_as: Prop<ContextMenuTriggerAs>,
    /// Minimum width of the popup surface. Defaults to 160pt.
    pub menu_width: Prop<Option<DefiniteLength>>,
    /// Size scale for menu rows. Defaults to md.
    #[prop(default)]
    pub size: Prop<FieldSize>,
    /// Accessible name of the menu surface.
    pub label: Prop<Option<SharedString>>,
    /// Suppress opening the menu when true.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Surface policy: popover, bottom-sheet, or adaptive.
    pub presentation: Prop<Option<DropdownMenuPresentation>>,
}

/// Events emitted by ContextMenu.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContextMenuEvent {
    /// Emitted when the menu opens or closes.
    #[args(event)]
    OpenChange(bool),
    /// Emitted if a data-driven menu action reports an error.
    #[args(event)]
    ActionError(SharedString),
}

fn clamp_anchor(pos: Point<Points>, bounds: Option<Bounds<Points>>) -> (f32, f32) {
    let x = pos.x.0;
    let y = pos.y.0;
    if let Some(b) = bounds {
        let max_x = (b.size.width.0 - 1.0).max(0.0);
        let max_y = (b.size.height.0 - 1.0).max(0.0);
        (x.clamp(0.0, max_x), y.clamp(0.0, max_y))
    } else {
        (x.max(0.0), y.max(0.0))
    }
}

/// Context menu positioned at the cursor or long-press point inside its trigger.
#[component]
pub fn ContextMenu(props: ContextMenuProps, cx: Scope<ContextMenuEvent>) -> impl IntoElement {
    let host = cx.__host();
    let outer_media = super::media_theme::current_media_scope();
    let outer_icon = theme::icon_foreground_inheritance();
    super::media_theme::reset_media_theme_scope();
    theme::enable_icon_foreground_inheritance();
    let open = signal(false);
    let anchor_pos = signal((0.0_f32, 0.0_f32));
    let bounds = signal(None::<Bounds<Points>>);
    let trigger_ref = element_ref();
    let cursor_anchor = element_ref();

    let set_open = move |next: bool| {
        if open.get_untracked() != next {
            open.set(next);
            cx.emit(ContextMenuEvent::OpenChange(next));
        }
    };

    effect(move || {
        if props.is_disabled.get() && open.get_untracked() {
            set_open(false);
        }
    });

    let open_memo = computed(move || open.get());
    let context = MenuSurfaceContext::new(open_memo, Rc::new(move |_| set_open(false)), None);
    provide_context(context.clone());

    let compact_touch = super::popover::latched_sheet_open(
        move || open.get(),
        || crate::PopoverPresentation::Adaptive,
    );
    provide_context(MenuOpening { compact_touch });
    provide_context(MenuSizeContext(computed(move || props.size.get())));

    let sheet_mode = super::popover::latched_sheet_open(
        move || open.get(),
        move || match props.presentation.get().unwrap_or_default() {
            DropdownMenuPresentation::Popover => crate::PopoverPresentation::Popover,
            DropdownMenuPresentation::BottomSheet => crate::PopoverPresentation::BottomSheet,
            DropdownMenuPresentation::Adaptive => crate::PopoverPresentation::Adaptive,
        },
    );

    let panel = context.panel();
    let focus_inside = stored(false);
    panel.on_focus_in(move || {
        focus_inside.replace(true);
    });
    panel.on_focus_out(move || {
        focus_inside.replace(false);
    });

    let return_focus = stored(None::<ElementRef>);
    let previous = stored(false);
    let focus_context = context.clone();
    effect(move || {
        let shown = open.get();
        if previous.replace(shown)
            && !shown
            && (focus_inside.get() || focus_context.owns_focus())
            && let Some(target) = return_focus.replace(None)
        {
            target.focus();
        }
    });

    let menu_label = move || -> SharedString {
        props
            .label
            .get()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| local("Context menu", "上下文菜单").into())
    };

    let ctx_menu_open = context.clone();
    let long_press_open = context.clone();
    let surface_context = context;
    let menu_open_memo = computed(move || open.get());
    let menu_presence =
        theme::LayerPresence::new(move || menu_open_memo.get(), theme::DURATION_EXIT, false);

    view()
        .element_ref(&trigger_ref)
        .role(AccessibilityRole::Group)
        .focusable(false)
        .relative()
        .style_when(
            move || props.trigger_as.get() == ContextMenuTriggerAs::Span,
            |s| s.flex_row().items_center().self_start(),
        )
        .on_layout(move |b: &Bounds<Points>| bounds.set(Some(*b)))
        .on_context_menu(move |e: &nsh_core::ContextMenuEvent| {
            if props.is_disabled.get_untracked() {
                return;
            }
            let b = bounds.get_untracked();
            if e.pointer_type.is_none() {
                let start_x = if effective_rtl() {
                    b.map_or(0.0, |b| (b.size.width.0 - 1.0).max(0.0))
                } else {
                    0.0
                };
                let bottom_y = b.map_or(0.0, |b| b.size.height.0);
                anchor_pos.set((start_x, bottom_y));
            } else {
                anchor_pos.set(clamp_anchor(e.position, b));
            }
            return_focus.replace(super::search_handles::focused_opener());
            set_open(true);
            if e.pointer_type.is_none() {
                ctx_menu_open.focus_first();
            } else {
                ctx_menu_open.focus_menu();
            }
        })
        .on_long_press(move |e: &PressEvent| {
            if props.is_disabled.get_untracked() {
                return;
            }
            anchor_pos.set(clamp_anchor(e.position, bounds.get_untracked()));
            return_focus.replace(super::search_handles::focused_opener());
            set_open(true);
            long_press_open.focus_menu();
        })
        .child(super::media_theme::restore_media_theme_scope(
            outer_media,
            move || {
                theme::restore_icon_foreground_inheritance(outer_icon);
                dynamic(move || props.children.get().render(host, "children"))
            },
        ))
        .child(
            view()
                .element_ref(&cursor_anchor)
                .absolute()
                .left(move || px(anchor_pos.get().0))
                .top(move || px(anchor_pos.get().1))
                .w(px(1.0))
                .h(px(1.0))
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true),
        )
        .child(when(
            move || menu_presence.rendered.get(),
            move || {
                provide_context(super::menu_surface::MenuSurfacePresence {
                    presence: menu_presence,
                    is_open: menu_open_memo,
                });
                let surface_context = surface_context.clone();
                dynamic(move || {
                    let sheet = sheet_mode.get();
                    render_menu_surface(
                        surface_context.clone(),
                        MenuSurfaceOptions {
                            test_id: None,
                            anchor: cursor_anchor,
                            parent_panel: None,
                            sheet,
                            drill_in: false,
                            placement: Placement::Bottom.into_reactive(),
                            align: Align::Start.into_reactive(),
                            offset: px(0.0),
                            margin: px(8.0),
                            width: (move || Some(props.menu_width.get().unwrap_or(px(160.0).into())))
                                .into_reactive(),
                            max_height: (move || {
                                if sheet {
                                    px(window().height.0 * 0.85)
                                } else {
                                    px(300.0)
                                }
                            })
                            .into_reactive(),
                            label: (move || Some(menu_label())).into_reactive(),
                            on_hover: None,
                            has_regions: false,
                            popup_style: menu_surface_style(),
                            backdrop_style: Style::from(
                                StyleRefinement::default()
                                    .bg(theme::overlay_scrim()),
                            ),
                        },
                        Rc::new(|| dynamic(|| ())),
                        Rc::new(move || {
                            view()
                                .child(when(
                                    move || props.menu_content.get().is_some(),
                                    move || {
                                        dynamic(move || {
                                            props
                                                .menu_content
                                                .get()
                                                .map(|c| c.render(host, "menuContent"))
                                        })
                                    },
                                ))
                                .child(when(
                                    move || {
                                        props.menu_content.get().is_none()
                                            && props.items.get().is_some()
                                    },
                                    move || {
                                        render_menu_options(
                                            Rc::new(move || props.items.get().unwrap_or_default()),
                                            host,
                                            Rc::new(move |err| {
                                                cx.emit(ContextMenuEvent::ActionError(err))
                                            }),
                                            "items".into(),
                                        )
                                    },
                                ))
                                .into_element()
                        }),
                        Rc::new(|| dynamic(|| ())),
                    )
                })
            },
        ))
}
