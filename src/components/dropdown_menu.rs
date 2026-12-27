use super::{
    callback::{CallbackProp, SyncCallbackProp},
    field::{effective_rtl, inline_row},
    interaction::{self, FocusRingTone},
    menu_surface::{
        MenuRow, MenuSurfaceContext, MenuSurfaceOptions, menu_row_visibility, render_menu_surface,
    },
    node_content::NodeContent,
    popover::LayerPlacement,
};
use crate::{
    ButtonClickEvent, ButtonElevation, ButtonSize, ButtonVariant, FieldSize, IndicatorSize,
    MultiSelectionIndicatorState, SingleSelectionIndicatorState, SpinnerSize, button, theme,
};
use nsh_base::OpenChangeReason;
use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, Settles, TsTypes};
use nsh_core::{Checked, LineHeight, NodeId};
use nsh_core::{
    element::{Renderer, Style, StyleRefinement},
    keymap::When,
    prelude::*,
};
use std::{fmt, rc::Rc};

/// Optional guard provided by `TabMenu` so closing a menu because the user
/// clicked another tab in the strip does not steal focus back to the trigger.
#[derive(Clone, Copy)]
pub(crate) struct TabMenuFocusGuard(pub(crate) Signal<bool>);

/// Size scale propagated from ContextMenu / BreadcrumbItem menus to menu rows.
#[derive(Clone, Copy)]
pub(crate) struct MenuSizeContext(pub Memo<FieldSize>);

fn current_menu_size() -> FieldSize {
    use_context::<MenuSizeContext>()
        .map(|ctx| ctx.0.get())
        .unwrap_or(FieldSize::Md)
}

fn menu_indicator_size() -> IndicatorSize {
    match current_menu_size() {
        FieldSize::Lg => IndicatorSize::Md,
        FieldSize::Sm | FieldSize::Md => IndicatorSize::Sm,
    }
}

fn menu_children(content: Prop<NodeContent>, host: NodeId, key: &'static str) -> AnyElement {
    dynamic(move || content.get().render(host, key))
}

macro_rules! native_menu_children {
    ($($element:ty),+ $(,)?) => {
        $(impl $element {
            /// Append native content while preserving existing and reactive children.
            pub fn child(mut self, content: impl IntoElement) -> Self {
                let previous = self.__element().__props_mut().children;
                let content = NodeContent::element(content);
                self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
            }
        })+
    };
}

native_menu_children!(
    DropdownMenuElement,
    DropdownMenuSubMenuElement,
    DropdownMenuGroupElement,
    DropdownMenuRadioGroupElement,
);

/// Props for an action menu opened by a button.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// Visible and accessible label of the button that opens the menu.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Upstream standard trigger configuration.
    pub button: Prop<Option<DropdownMenuButtonProps>>,
    /// Custom control; NSH attaches menu interaction to its rendered wrapper.
    pub render_trigger: Prop<Option<Renderer<DropdownMenuTriggerProps>>>,
    /// Controlled menu visibility; takes precedence over the open alias.
    pub is_menu_open: Prop<Option<bool>>,
    /// Requested surface; defaults to an anchored popover.
    pub presentation: Prop<Option<DropdownMenuPresentation>>,
    /// Minimum popup width; content may grow within the viewport.
    pub menu_width: Prop<Option<DefiniteLength>>,
    /// Maximum popup height in points; defaults to 300.
    pub menu_max_height: Prop<Option<Points>>,
    /// Show the default trigger caret unless endContent replaces it.
    #[prop(default = true)]
    pub has_chevron: Prop<bool>,
    /// Alignment along the selected placement axis; defaults to start.
    pub alignment: Prop<Option<Align>>,
    /// Content above the action rows.
    pub header: Prop<Option<NodeContent>>,
    /// Content below the action rows.
    pub footer: Prop<Option<NodeContent>>,
    /// Data-driven menu entries; label, description and decorative fields accept UI content.
    pub items: Prop<Option<Vec<DropdownMenuOption>>>,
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
    pub placement: Prop<LayerPlacement>,
    /// Alignment along the trigger.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Menu rows, dividers, and submenus.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

/// Visibility requests from the trigger, menu or keyboard.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// Set `open` to accept a request when visibility is controlled.
    /// Leaving with Tab reports the `focus` reason.
    #[args(event)]
    OpenChange(bool),
    /// The trigger requested opening or closing.
    Click,
    /// A data-driven action callback rejected.
    #[args(event)]
    ActionError(SharedString),
}

#[derive(Debug, Clone, PartialEq, Props)]
pub(super) struct BreadcrumbDropdownMenuProps {
    pub button: Prop<Option<DropdownMenuButtonProps>>,
    pub items: Prop<Option<Vec<DropdownMenuOption>>>,
    #[prop(default)]
    pub children: Prop<NodeContent>,
    #[prop(default)]
    pub is_current: Prop<bool>,
    #[prop(default)]
    pub supporting: Prop<bool>,
}

#[component]
pub(super) fn BreadcrumbDropdownMenu(
    props: BreadcrumbDropdownMenuProps,
    cx: Scope<DropdownMenuEvent>,
) -> impl IntoElement {
    let is_current = computed(move || props.is_current.get());
    let supporting = computed(move || props.supporting.get());
    render_dropdown_menu(
        DropdownMenuProps {
            label: Default::default(),
            button: props.button,
            render_trigger: Default::default(),
            is_menu_open: Default::default(),
            presentation: Default::default(),
            menu_width: Default::default(),
            menu_max_height: Default::default(),
            has_chevron: true.into(),
            alignment: Default::default(),
            header: Default::default(),
            footer: Default::default(),
            items: props.items,
            disabled: Default::default(),
            open: Default::default(),
            default_open: Default::default(),
            placement: Default::default(),
            align: Align::Start.into(),
            children: props.children,
        },
        cx,
        Some(super::breadcrumbs::BreadcrumbMenuTrigger {
            is_current,
            supporting,
        }),
    )
}

/// An action menu with explicit popover, sheet and adaptive presentation.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    render_dropdown_menu(props, cx, None)
}

fn render_dropdown_menu(
    props: DropdownMenuProps,
    cx: Scope<DropdownMenuEvent>,
    breadcrumb_menu: Option<super::breadcrumbs::BreadcrumbMenuTrigger>,
) -> impl IntoElement {
    let outer_surface = theme::inherits_surface_foreground();
    let outer_icon = theme::icon_foreground_inheritance();
    let outer_media = super::media_theme::current_media_scope();
    super::media_theme::reset_media_theme_scope();
    theme::enable_icon_foreground_inheritance();
    let own_open = signal(props.default_open.get_untracked());
    let controlled = move || props.is_menu_open.get().or_else(|| props.open.get());
    let open = computed(move || controlled().unwrap_or_else(|| own_open.get()));
    let request = move |next, reason| {
        if untracked(controlled).is_none() {
            own_open.set(next);
        }
        cx.emit(DropdownMenuEvent::OpenChange(next));
        if reason == OpenChangeReason::TriggerPress {
            cx.emit(DropdownMenuEvent::Click);
        }
    };
    let trigger_width = signal(px(0.));
    let trigger_name = signal(None::<SharedString>);
    let anchor = element_ref();
    let button_focus_ref = element_ref();
    let trigger_ref = DropdownMenuTriggerRef::new();
    let tab_menu_focus_guard = use_context::<TabMenuFocusGuard>();
    let context =
        MenuSurfaceContext::new(open, Rc::new(move |reason| request(false, reason)), None);
    provide_context(context.clone());
    let compact_touch = super::popover::latched_sheet_open(
        move || open.get(),
        || crate::PopoverPresentation::Adaptive,
    );
    provide_context(MenuOpening { compact_touch });
    let sheet_mode = super::popover::latched_sheet_open(
        move || open.get(),
        move || match props.presentation.get().unwrap_or_default() {
            DropdownMenuPresentation::Popover => crate::PopoverPresentation::Popover,
            DropdownMenuPresentation::BottomSheet => crate::PopoverPresentation::BottomSheet,
            DropdownMenuPresentation::Adaptive => crate::PopoverPresentation::Adaptive,
        },
    );
    let panel = context.panel();
    let key_context = context.clone();
    let trigger_focused = signal(false);
    anchor.on_focus_in(move || trigger_focused.set(true));
    anchor.on_focus_out(move || trigger_focused.set(false));
    effect(move || {
        if trigger_focused.get() && !open.get() {
            for (key, last) in [("down", false), ("up", true)] {
                let menu = key_context.clone();
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::NotEditing,
                        ..Default::default()
                    },
                    move |_| {
                        request(true, OpenChangeReason::TriggerPress);
                        if last {
                            menu.focus_last();
                        } else {
                            menu.focus_first();
                        }
                    },
                );
            }
        }
    });
    provide_context(MenuTriggerAccessibilityContext { panel });
    if let Some(style) = breadcrumb_menu {
        provide_context(Some(super::button::BreadcrumbButtonStyle(style)));
    }
    let opened_on_down = stored(false);
    let claimed_trigger = Rc::new(std::cell::Cell::new(None::<ElementRef>));
    let down_context = context.clone();
    let up_context = context.clone();
    provide_context(Some(super::button::ButtonPressDownContext {
        claim: Rc::new(move |handle: ElementRef| {
            if claimed_trigger.get().is_some() {
                return false;
            }
            claimed_trigger.set(Some(handle));
            let claimed = claimed_trigger.clone();
            cleanup(move || {
                if claimed.get() == Some(handle) {
                    claimed.set(None);
                }
            });
            true
        }),
        on_down: Rc::new(move |press: &PressEvent| {
            use nsh_core::{element::idiom, platform::Idiom};
            if press.clicks == 0 || props.render_trigger.get_untracked().is_some() {
                return;
            }
            let blocked = props
                .button
                .get_untracked()
                .map(|button| {
                    button.is_disabled || (button.is_loading && !button.is_interruptible)
                })
                .unwrap_or_else(|| props.disabled.get_untracked());
            if matches!(idiom(), Idiom::Phone | Idiom::Pad) || blocked {
                return;
            }
            if open.get_untracked() {
                opened_on_down.replace(false);
                return;
            }
            opened_on_down.replace(true);
            down_context.begin_pointer_drag();
            request(true, OpenChangeReason::TriggerPress);
            down_context.focus_menu();
        }),
        on_drag_end: Rc::new(move || {
            let up_context = up_context.clone();
            after_answer(move || {
                up_context.clear_pointer_drag();
            });
        }),
    }));
    let focus_inside = stored(false);
    panel.on_focus_in(move || {
        focus_inside.replace(true);
    });
    panel.on_focus_out(move || {
        focus_inside.replace(false);
    });
    let previous = stored(false);
    let focus_context = context.clone();
    let restore_ref = trigger_ref.clone();
    effect(move || {
        let shown = open.get();
        if !shown {
            opened_on_down.replace(false);
        }
        if previous.replace(shown) && !shown && (focus_inside.get() || focus_context.owns_focus()) {
            let suppress_restore = tab_menu_focus_guard.is_some_and(|guard| {
                let was = guard.0.get_untracked();
                guard.0.set(false);
                was
            });
            if suppress_restore {
                return;
            }
            if props.render_trigger.get_untracked().is_some() {
                restore_ref.restore(panel);
            } else {
                button_focus_ref.focus_back(panel);
            }
        }
    });
    let trigger_context = context.clone();
    let trigger_host = super::media_theme::restore_media_theme_scope(outer_media, move || {
        let trigger_context = trigger_context.clone();
        let trigger = dynamic(move || {
        if let Some(render) = props.render_trigger.get() {
            let click_context = trigger_context.clone();
            let next = !open.get();
            return menu_trigger_accessibility()
                .is_open(open)
                .children(
                    render
                        .render(
                            "trigger",
                            DropdownMenuTriggerProps {
                                id: format!("{}-trigger", trigger_context.panel_id()).into(),
                                aria_controls: trigger_context.panel_id(),
                                trigger_ref: trigger_ref.clone(),
                                is_menu_open: open.get(),
                                aria_expanded: open.get(),
                                aria_haspopup: if props.header.get().is_some()
                                    || props.footer.get().is_some()
                                {
                                    "dialog"
                                } else {
                                    "menu"
                                }
                                .into(),
                                on_click: DropdownMenuTriggerAction::new(move |event| {
                                    click_context.clear_pointer_drag();
                                    let is_keyboard =
                                        event.is_some_and(|event| event.detail == Some(0.));
                                    if !is_keyboard && opened_on_down.replace(false) {
                                        return;
                                    }
                                    opened_on_down.replace(false);
                                    if untracked(|| open.try_get())
                                        .is_some_and(|shown| shown != next)
                                    {
                                        request(next, OpenChangeReason::TriggerPress);
                                        if next {
                                            if is_keyboard {
                                                click_context.focus_first();
                                            } else {
                                                click_context.focus_menu();
                                            }
                                        }
                                    }
                                }),
                            },
                        )
                        .element_ref(&anchor)
                        .on_layout(move |bounds: &Bounds<Points>| {
                            trigger_width.set(bounds.size.width);
                            spawn(async move {
                                trigger_name.set(Some(anchor.text_content().await.into()));
                            });
                        }),
                )
                .into_element();
        }
        let config = props
            .button
            .get()
            .unwrap_or_else(|| DropdownMenuButtonProps {
                label: if props.label.get().is_empty() {
                    if locale().language() == "zh" {
                        "菜单".into()
                    } else {
                        "Menu".into()
                    }
                } else {
                    props.label.get()
                },
                ..Default::default()
            });
        let has_chevron =
            props.has_chevron.get() && !config.is_icon_only && config.end_content.is_none();
        let click_context = trigger_context.clone();
        let is_disabled = move || {
            props
                .button
                .get()
                .map(|button| button.is_disabled)
                .unwrap_or_else(|| props.disabled.get())
        };
        let show_pressed_tint = matches!(
            config.variant,
            ButtonVariant::Ghost | ButtonVariant::Secondary
        );
        let is_fill_width = matches!(config.width, Some(DefiniteLength::Fraction(_)));
        let trigger_btn = button(config.label)
            .element_ref(&button_focus_ref)
            .on_layout(move |bounds: &Bounds<Points>| {
                trigger_width.set(bounds.size.width);
                spawn(async move {
                    trigger_name.set(Some(anchor.text_content().await.into()));
                });
            })
            .on_click_event(move |event| {
                click_context.clear_pointer_drag();
                let is_keyboard = event.press().clicks == 0;
                if !is_keyboard && opened_on_down.replace(false) {
                    return;
                }
                opened_on_down.replace(false);
                let next = !open.get_untracked();
                request(next, OpenChangeReason::TriggerPress);
                if next {
                    if is_keyboard {
                        click_context.focus_first();
                    } else {
                        click_context.focus_menu();
                    }
                }
            })
            .is_disabled(is_disabled)
            .variant(config.variant)
            .size(config.size)
            .elevation(config.elevation)
            .is_loading(config.is_loading)
            .is_interruptible(config.is_interruptible)
            .click_action(config.click_action)
            .is_icon_only(config.is_icon_only)
            .width(config.width)
            .tooltip(config.tooltip)
            .href(config.href)
            .when_some(config.icon, |button, icon| {
                button.icon(NodeContent::new(move || {
                    icon.render(cx.__host(), "button:icon")
                }))
            })
            .when_some(config.children, |button, children| {
                button.children(NodeContent::new(move || {
                    children.render(cx.__host(), "button:children")
                }))
            })
            .when_some(config.end_content, |button, content| {
                button.end_content(NodeContent::new(move || {
                    content.render(cx.__host(), "button:end")
                }))
            })
            .when(has_chevron, |button| {
                let chevron_size = if breadcrumb_menu.is_some() {
                    crate::IconSize::Xsm
                } else {
                    crate::IconSize::Sm
                };
                button.end_content(NodeContent::new(move || {
                    crate::icon("chevronDown").size(chevron_size)
                }))
            });
        view()
            .element_ref(&anchor)
            .relative()
            .when(!is_fill_width, |v| v.self_start())
            .child(menu_trigger_accessibility().is_open(open).children(trigger_btn))
            .child(when(
                move || open.get() && show_pressed_tint && trigger_width.get().0 > 0.,
                move || {
                    view()
                        .absolute()
                        .top(px(0.))
                        .bottom(px(0.))
                        .left(px(0.))
                        .w(move || trigger_width.get())
                        .rounded(theme::radius_element)
                        .bg(|| theme::button_pressed(interaction::transparent_fill()))
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                },
            ))
            .into_element()
        });
        view()
            .style_when(
                move || !outer_surface && !outer_icon.is_some_and(|flag| flag.get()),
                |s| s.text_color(theme::foreground()),
            )
            .child(trigger)
    });
    let menu_open_memo = computed(move || open.get());
    let menu_presence =
        theme::LayerPresence::new(move || menu_open_memo.get(), theme::DURATION_EXIT, false);
    view()
        .child(trigger_host)
        .child(when(
            move || menu_presence.rendered.get(),
            move || {
                provide_context(None::<super::button::BreadcrumbButtonStyle>);
                provide_context(super::menu_surface::MenuSurfacePresence {
                    presence: menu_presence,
                    is_open: menu_open_memo,
                });
                let context = context.clone();
                let surface_mode = computed(move || {
                    (
                        sheet_mode.get(),
                        props.header.get().is_some() || props.footer.get().is_some(),
                    )
                });
                dynamic(move || {
                    let (sheet, has_regions) = surface_mode.get();
                    render_menu_surface(
                        context.clone(),
                        MenuSurfaceOptions {
                            test_id: None,
                            anchor,
                            parent_panel: None,
                            sheet,
                            drill_in: false,
                            placement: (move || props.placement.get().physical(effective_rtl()))
                                .into_reactive(),
                            align: (move || {
                                props.alignment.get().unwrap_or_else(|| props.align.get())
                            })
                            .into_reactive(),
                            offset: px(6.),
                            margin: px(8.),
                            width: (move || {
                                Some(props.menu_width.get().unwrap_or(trigger_width.get().into()))
                            })
                            .into_reactive(),
                            max_height: (move || {
                                if sheet {
                                    px(window().height.0 * 0.85)
                                } else {
                                    props.menu_max_height.get().unwrap_or(px(300.))
                                }
                            })
                            .into_reactive(),
                            label: (move || {
                                props
                                    .button
                                    .get()
                                    .map(|button| button.label)
                                    .filter(|label| !label.trim().is_empty())
                                    .or_else(|| {
                                        trigger_name
                                            .get()
                                            .filter(|label| !label.trim().is_empty())
                                    })
                                    .or_else(|| {
                                        let label = props.label.get();
                                        (!label.trim().is_empty()).then_some(label)
                                    })
                            })
                            .into_reactive(),
                            on_hover: None,
                            has_regions,
                            popup_style: menu_surface_style(),
                            backdrop_style: Style::from(
                                StyleRefinement::default()
                                    .bg(theme::overlay_scrim()),
                            ),
                        },
                        Rc::new(move || menu_content(props.header, cx.__host(), "header")),
                        Rc::new(move || {
                            view()
                                .child(when(
                                    move || props.items.get().is_none(),
                                    move || menu_children(props.children, cx.__host(), "children"),
                                ))
                                .child(render_menu_options(
                                    Rc::new(move || props.items.get().unwrap_or_default()),
                                    cx.__host(),
                                    Rc::new(move |err| cx.emit(DropdownMenuEvent::ActionError(err))),
                                    "items".into(),
                                ))
                                .into_element()
                        }),
                        Rc::new(move || menu_content(props.footer, cx.__host(), "footer")),
                    )
                })
            },
        ))
}

#[derive(Clone)]
struct MenuTriggerAccessibilityContext {
    panel: ElementRef,
}

pub(crate) fn current_menu_panel_ref() -> Option<ElementRef> {
    use_context::<MenuTriggerAccessibilityContext>().map(|context| context.panel)
}
#[derive(Clone, Debug, PartialEq, Props)]
struct MenuTriggerAccessibilityProps {
    is_open: Prop<bool>,
    children: Prop<Option<Slot>>,
}
#[component]
fn MenuTriggerAccessibility(props: MenuTriggerAccessibilityProps) -> impl IntoElement {
    let context = use_context::<MenuTriggerAccessibilityContext>();
    let breadcrumb = use_context::<super::breadcrumbs::BreadcrumbCurrent>();
    let panel = context.as_ref().map(|context| context.panel);
    props.children.place(move |trigger| {
        trigger
            .accessibility_controls(move || props.is_open.get().then_some(panel).flatten())
            .accessibility_state(move || AccessibilityState {
                current: breadcrumb.and_then(|c| c.0.get()),
                expanded: Some(props.is_open.get()),
                has_popup: true,
                ..Default::default()
            })
    })
}

fn menu_icon(
    content: Prop<Option<NodeContent>>,
    host: NodeId,
    disabled: impl Fn() -> bool + Copy + 'static,
    destructive: impl Fn() -> bool + Copy + 'static,
) -> AnyElement {
    dynamic(move || {
        content.get().map(|content| {
            view()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .text_color(move || {
                    if disabled() {
                        theme::text_disabled()
                    } else if destructive() {
                        theme::danger()
                    } else {
                        theme::secondary_foreground()
                    }
                })
                .child(super::icon::render_icon(&content, host, "menu:icon", px(16.)))
        })
    })
}

fn menu_description_view(description_content: impl IntoElement) -> View {
    view()
        .text_size(px(12.0))
        .line_height(LineHeight::Points(px(16.0)))
        .text_color(theme::secondary_foreground)
        .child(description_content)
}

pub(crate) fn menu_surface_style() -> Style {
    let base = StyleRefinement::default()
        .p(px(4.))
        .rounded(px(12.))
        .border(px(0.))
        .bg(theme::background_popover())
        .text_color(theme::portal_foreground());
    Style::from(ButtonElevation::Low.style(base))
}

#[derive(Clone, Copy)]
pub(crate) struct MenuOpening {
    pub(crate) compact_touch: Memo<bool>,
}

/// The surface used for a root dropdown menu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DropdownMenuPresentation {
    #[default]
    Popover,
    #[prop(rename = "bottom-sheet")]
    BottomSheet,
    Adaptive,
}

/// How a submenu presents its next level of actions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DropdownMenuSubMenuPresentation {
    Flyout,
    #[prop(rename = "drill-in")]
    DrillIn,
    #[default]
    Adaptive,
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
    pub label: Prop<Option<NodeContent>>,
    /// Optional explanation beneath the label.
    pub description: Prop<Option<NodeContent>>,
    /// Decorative content before the label.
    pub icon: Prop<Option<NodeContent>>,
    /// Content after the primary text.
    pub end_content: Prop<Option<NodeContent>>,
    /// Destination opened when the action is selected.
    pub href: Prop<Option<SharedString>>,
    /// Receives the native click event; preventDefault keeps the menu open and skips navigation.
    #[prop(rename = "onClick")]
    pub click_handler: Prop<Option<SyncCallbackProp<ButtonClickEvent>>>,
    /// Prevent activation while exposing the disabled state.
    pub is_disabled: Prop<Option<bool>>,
    /// Whether selecting this row closes its menu.
    pub has_close_on_select: Prop<Option<bool>>,
    /// Dim the action and prevent selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// If supplied, expose a checkbox menu item with a caller-owned value.
    pub checked: Prop<Option<bool>>,
    /// Choose the default or destructive color.
    #[prop(default)]
    pub variant: Prop<DropdownMenuItemVariant>,
    /// Whether choosing the item closes the menu.
    pub close_on_select: Prop<Option<bool>>,
}

/// Selection of an enabled action.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuItemEvent {
    /// An enabled row was activated by a pointer or the keyboard.
    Select,
}

fn row_style(style: StyleRefinement, size: FieldSize, is_choice: bool) -> StyleRefinement {
    let base = inline_row(style, effective_rtl())
        .items_center()
        .w_full()
        .gap(px(8.0))
        .rounded(px(8.));
    match size {
        FieldSize::Sm => base
            .min_h(px(28.0))
            .px(px(8.0))
            .py(px(4.0))
            .text_size(px(12.0))
            .line_height(LineHeight::Points(px(16.0))),
        FieldSize::Md => base
            .min_h(px(32.0))
            .px(px(8.0))
            .py(px(6.0))
            .text_size(px(14.0))
            .line_height(LineHeight::Points(px(20.0))),
        FieldSize::Lg => base
            .min_h(px(36.0))
            .px(px(12.0))
            .py(px(if is_choice { 6.0 } else { 8.0 }))
            .text_size(px(14.0))
            .line_height(LineHeight::Points(px(20.0))),
    }
}

/// An action or checkable row. The caller handles its selected action.
#[component]
pub fn DropdownMenuItem(
    props: DropdownMenuItemProps,
    cx: Scope<DropdownMenuItemEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let (label, label_content) = menu_text(props.label, cx.__host(), "label");
    let (description, description_content) =
        menu_text(props.description, cx.__host(), "description");
    let disabled = move || {
        props
            .is_disabled
            .get()
            .unwrap_or_else(|| props.disabled.get())
    };
    let close_on_select = move || {
        props
            .has_close_on_select
            .get()
            .or_else(|| props.close_on_select.get())
            .unwrap_or_else(|| props.checked.get().is_none())
    };
    let context = use_context::<MenuSurfaceContext>();
    let chosen = context.clone();
    let dispatching = signal(false);
    let activate = move |press| {
        if untracked(disabled) || dispatching.get_untracked() {
            return;
        }
        dispatching.set(true);
        let event = ButtonClickEvent::new(press);
        let cancelled = Rc::new(std::cell::Cell::new(false));
        let result = props.click_handler.get_untracked().map(|handler| {
            let event_after = event.clone();
            let cancelled = cancelled.clone();
            handler.call_with_after(
                event,
                Some(Box::new(move || {
                    cancelled.set(event_after.default_prevented())
                })),
            )
        });
        let href = props.href.get_untracked();
        let close = untracked(close_on_select);
        let chosen = chosen.clone();
        let owner = chosen.clone();
        let dispatch = move || {
            spawn(async move {
                let result = match result {
                    Some(result) => result.await,
                    None => Ok(()),
                };
                let row_alive = dispatching.try_set(false);
                if let Err(error) = result {
                    eprintln!("DropdownMenuItem onClick: {error}");
                    return;
                }
                if row_alive {
                    cx.emit(DropdownMenuItemEvent::Select);
                }
                if cancelled.get() {
                    return;
                }
                if let Some(href) = href
                    && nsh_core::open_url::check_url(&href).is_ok()
                {
                    drop(open_url(href.to_string()));
                }
                if close && let Some(context) = chosen {
                    context.close(OpenChangeReason::Select);
                }
            });
        };
        if let Some(owner) = owner {
            owner.with_root_owner(dispatch);
        } else {
            dispatch();
        }
    };
    let is_destructive = move || props.variant.get() == DropdownMenuItemVariant::Destructive;
    MenuRow::selectable_view(context, label, disabled, activate)
        .role(move || {
            if props.checked.get().is_some() {
                AccessibilityRole::MenuItemCheckbox
            } else {
                AccessibilityRole::Menuitem
            }
        })
        .optional_accessibility_description(move || {
            interaction::disabled_accessibility_description(disabled(), None, description.get())
        })
        .accessibility_state(move || AccessibilityState {
            checked: props.checked.get().map(|checked| {
                if checked {
                    Checked::True
                } else {
                    Checked::False
                }
            }),
            ..Default::default()
        })
        .inline_style(move || {
            let s = row_style(
                StyleRefinement::default(),
                current_menu_size(),
                props.checked.get().is_some(),
            );
            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
            let s = if disabled() {
                s.opacity(0.5).text_color(theme::text_disabled())
            } else if is_destructive() {
                s.text_color(theme::danger())
            } else {
                s.text_color(theme::ambient_foreground())
            };
            Style::from(s)
        })
        .hover(move |style| {
            style.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_hover(interaction::transparent_fill())
                }
            })
        })
        .active(move |style| {
            style.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_pressed(interaction::transparent_fill())
                }
            })
        })
        .focus(|style| style.bg(theme::neutral))
        .focus_visible(|style| interaction::focus_ring_style(style, FocusRingTone::Accent))
        .child(when(
            move || props.checked.get().is_some(),
            move || {
                crate::checkbox_indicator()
                    .state(move || {
                        if props.checked.get() == Some(true) {
                            MultiSelectionIndicatorState::Checked
                        } else {
                            MultiSelectionIndicatorState::Unchecked
                        }
                    })
                    .size(menu_indicator_size)
                    .is_disabled(disabled)
            },
        ))
        .child(menu_icon(props.icon, cx.__host(), disabled, is_destructive))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(label_content)
                .child(menu_description_view(description_content)),
        )
        .child(menu_content(props.end_content, cx.__host(), "end"))
}

impl DropdownMenuItemElement {
    /// A click handler that does not need the event snapshot.
    pub fn on_click(self, handler: impl Fn() + 'static) -> Self {
        self.click_handler(SyncCallbackProp::new(move |_| handler()))
    }
    /// Receives the cancellable native click before close and navigation.
    pub fn on_click_event(self, handler: impl Fn(ButtonClickEvent) + 'static) -> Self {
        self.click_handler(SyncCallbackProp::new(handler))
    }
}

/// A visual separator between adjacent sets of actions.
#[component]
pub fn DropdownMenuDivider() -> impl IntoElement {
    menu_row_visibility(view(), use_context::<MenuSurfaceContext>())
        .accessible(true)
        .accessibility_orientation(Some(nsh_core::geometry::Axis::Horizontal))
        .h(px(1.0))
        .my(px(4.0))
        .mx(px(4.0))
        .bg(theme::border)
}

/// Props for a row that opens a nested menu.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuSubMenuProps {
    /// UI test identifier of the open submenu panel.
    pub menu_data_test_id: Prop<Option<SharedString>>,
    /// Visible label and accessible name of the row.
    pub label: Prop<Option<NodeContent>>,
    /// Supporting content below the primary label.
    pub description: Prop<Option<NodeContent>>,
    /// Decorative content before the label.
    pub icon: Prop<Option<NodeContent>>,
    /// Content after the primary text.
    pub end_content: Prop<Option<NodeContent>>,
    /// Prevent activation while exposing the disabled state.
    pub is_disabled: Prop<Option<bool>>,
    /// Show a loading indicator in place of the submenu caret.
    #[prop(default)]
    pub has_spinner: Prop<bool>,
    /// Minimum popup width; content may grow within the viewport.
    pub menu_width: Prop<Option<DefiniteLength>>,
    /// Content above the action rows.
    pub header: Prop<Option<NodeContent>>,
    /// Content below the action rows.
    pub footer: Prop<Option<NodeContent>>,
    /// Flyout, same-surface drill-in, or adaptive presentation.
    #[prop(default)]
    pub presentation: Prop<DropdownMenuSubMenuPresentation>,
    /// Hover-open delay in milliseconds; keyboard and touch open immediately.
    #[prop(default = 150.0)]
    pub delay: Prop<f64>,
    /// Delay after the pointer leaves the trigger and popup, in milliseconds.
    #[prop(default = 200.0)]
    pub hide_delay: Prop<f64>,
    /// Dim the row and prevent opening it.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Actions in the nested menu.
    pub children: Prop<NodeContent>,
}

/// A submenu that opens beside its row on desktop.
#[component]
pub fn DropdownMenuSubMenu(
    props: DropdownMenuSubMenuProps,
    cx: Scope<DropdownMenuSubMenuEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let (label, label_content) = menu_text(props.label, cx.__host(), "label");
    let (description, description_content) =
        menu_text(props.description, cx.__host(), "description");
    let disabled = move || {
        props
            .is_disabled
            .get()
            .unwrap_or_else(|| props.disabled.get())
    };
    let opening = use_context::<MenuOpening>();
    let drill_in = move || match props.presentation.get() {
        DropdownMenuSubMenuPresentation::Flyout => false,
        DropdownMenuSubMenuPresentation::DrillIn => true,
        DropdownMenuSubMenuPresentation::Adaptive => {
            opening.is_some_and(|opening| opening.compact_touch.get())
        }
    };
    let opened = signal(false);
    let generation = stored(0_u64);
    let hover_context = stored(None::<MenuSurfaceContext>);
    let hover_opened = stored(false);
    let over_row = signal(false);
    let over_panel = signal(false);
    let focus_inside = signal(false);
    let change = move |next| {
        if opened.get_untracked() != next {
            opened.set(next);
            cx.emit(DropdownMenuSubMenuEvent::OpenChange(next));
        }
    };
    let schedule = move |next: bool, delayed: bool| {
        // Drill-in is an explicit view-stack transition. A hidden parent row's
        // mouseleave must not schedule dismissal of the pushed level.
        if delayed && untracked(drill_in) {
            return;
        }
        let ticket = generation.get().wrapping_add(1);
        generation.replace(ticket);
        if delayed
            && !next
            && focus_inside.get_untracked()
            && (props.header.get_untracked().is_some() || props.footer.get_untracked().is_some())
        {
            return;
        }
        let milliseconds = if delayed {
            if next {
                props.delay.get_untracked()
            } else {
                props.hide_delay.get_untracked()
            }
        } else {
            0.
        };
        let apply = move || {
            if generation.get() == ticket && (!next || !untracked(disabled)) {
                if next && !opened.get_untracked() {
                    hover_opened.replace(delayed);
                    if delayed {
                        hover_context.with(|context| {
                            if let Some(context) = context {
                                context.open_hover();
                            }
                        });
                    }
                }
                change(next);
            }
        };
        if milliseconds > 0. && milliseconds.is_finite() {
            drop(nsh_core::element::set_timeout(
                std::time::Duration::from_secs_f64((milliseconds / 1000.).min(86400.)),
                apply,
            ));
        } else {
            apply();
        }
    };
    effect(move || {
        if disabled() {
            schedule(false, false);
        }
    });
    let parent = use_context::<MenuSurfaceContext>();
    let anchor = element_ref();
    let submenu_open_memo = computed(move || opened.get());
    let submenu_presence =
        theme::LayerPresence::new(move || submenu_open_memo.get(), theme::DURATION_EXIT, false);
    let child = MenuSurfaceContext::new(
        submenu_open_memo,
        Rc::new(move |_| change(false)),
        parent.clone(),
    );
    provide_context(child.clone());
    hover_context.replace(Some(child.clone()));
    let child_panel = child.panel();
    child_panel.on_focus_in(move || {
        focus_inside.set(true);
        generation.replace(generation.get().wrapping_add(1));
    });
    child_panel.on_focus_out(move || {
        focus_inside.set(false);
        if !over_row.get_untracked() && !over_panel.get_untracked() {
            schedule(false, true);
        }
    });
    child.set_leave(Rc::new(move |reason| {
        schedule(false, false);
        if reason != OpenChangeReason::Focus {
            anchor.focus_back(child_panel);
        }
    }));
    if let Some(parent) = &parent {
        parent.set_close_child(Rc::new(move |reason| {
            schedule(false, reason == OpenChangeReason::Hover)
        }));
    }
    let keyed = child.clone();
    let enter: Rc<dyn Fn()> = Rc::new(move || {
        if !untracked(disabled) {
            schedule(true, false);
            keyed.focus_first();
        }
    });
    let registration = parent.as_ref().map(|parent| {
        parent.register(
            anchor,
            Rc::new(move || label.get()),
            Rc::new(disabled),
            enter.clone(),
            Some(enter.clone()),
        )
    });
    let tab = registration.clone();
    let pressed = registration.clone();
    let hovered = registration;
    let click_child = child.clone();
    let row = interaction::interactive_cursor(
        menu_row_visibility(view(), parent.clone())
            .element_ref(&anchor)
            .role(AccessibilityRole::Menuitem)
            .project_data("disabled", disabled)
            .focusable(move || tab.as_ref().is_none_or(|row| row.is_tab_stop()))
            .optional_accessibility_description(move || {
                interaction::disabled_accessibility_description(disabled(), None, description.get())
            })
            .accessibility_controls(Some(child_panel))
            .accessibility_state(move || AccessibilityState {
                expanded: Some(opened.get()),
                has_popup: true,
                ..Default::default()
            })
            .on_press(move |event: &PressEvent| {
                if untracked(disabled) {
                    return;
                }
                if let Some(row) = &pressed {
                    row.pressed();
                }
                if drill_in() {
                    schedule(true, false);
                    if event.clicks == 0 {
                        click_child.focus_first();
                    } else {
                        click_child.focus_menu();
                    }
                } else if opened.get_untracked() && !hover_opened.get() {
                    schedule(false, false);
                    anchor.focus_back(child_panel);
                } else {
                    schedule(true, false);
                    click_child.focus_first();
                }
                hover_opened.replace(false);
            })
            .inline_style(move || {
                let s = row_style(StyleRefinement::default(), current_menu_size(), false);
                let s = theme::transition_colors(s, theme::MotionSpec::FAST);
                let s = if opened.get() {
                    s.bg(theme::button_hover(interaction::transparent_fill()))
                } else {
                    s
                };
                let s = if disabled() {
                    s.opacity(0.5).text_color(theme::text_disabled())
                } else {
                    s.text_color(theme::ambient_foreground())
                };
                Style::from(s)
            })
            .justify_between()
            .on_mouse_enter(move |_: &MouseEvent| {
                if untracked(disabled) {
                    return;
                }
                if let Some(row) = &hovered {
                    row.hover();
                }
                over_row.set(true);
                schedule(true, true);
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                over_row.set(false);
                if !over_panel.get_untracked() {
                    schedule(false, true);
                }
            })
            .optional_label(label)
            .hover(move |style| {
                style.bg(move || {
                    if disabled() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        theme::button_hover(interaction::transparent_fill())
                    }
                })
            })
            .focus(|style| style.bg(theme::neutral))
            .focus_visible(|style| interaction::focus_ring_style(style, FocusRingTone::Accent))
            .child(menu_icon(props.icon, cx.__host(), disabled, || false))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(label_content)
                    .child(menu_description_view(description_content)),
            )
            .child(menu_content(props.end_content, cx.__host(), "end"))
            .child(when(
                move || props.has_spinner.get(),
                || {
                    crate::spinner()
                        .size(SpinnerSize::Sm)
                        .accessibility_elements_hidden(true)
                },
            ))
            .child(when(
                move || !props.has_spinner.get(),
                move || {
                    view()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .text_color(move || {
                            if disabled() {
                                theme::text_disabled()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .child(
                            crate::icon(move || {
                                if effective_rtl() {
                                    "chevronLeft"
                                } else {
                                    "chevronRight"
                                }
                            })
                            .size(crate::IconSize::Sm)
                            .color(crate::IconColor::Inherit),
                        )
                },
            )),
        move || !disabled(),
    );
    view().child(row).child(when(
        move || submenu_presence.rendered.get(),
        move || {
            provide_context(super::menu_surface::MenuSurfacePresence {
                presence: submenu_presence,
                is_open: submenu_open_memo,
            });
            let child = child.clone();
            let parent = parent.clone();
            let submenu_mode = computed(move || {
                (
                    drill_in(),
                    props.header.get().is_some() || props.footer.get().is_some(),
                )
            });
            dynamic(move || {
                let (is_drill_in, has_regions) = submenu_mode.get();
                render_menu_surface(
                    child.clone(),
                    MenuSurfaceOptions {
                        test_id: props.menu_data_test_id.get(),
                        anchor,
                        parent_panel: parent.as_ref().map(|parent| parent.panel()),
                        sheet: false,
                        drill_in: is_drill_in,
                        placement: (move || LayerPlacement::End.physical(effective_rtl()))
                            .into_reactive(),
                        align: Align::Start.into_reactive(),
                        offset: px(4.),
                        margin: px(8.),
                        width: (move || Some(props.menu_width.get().unwrap_or(px(160.).into())))
                            .into_reactive(),
                        max_height: (move || px(window().height.0 * 0.85)).into_reactive(),
                        has_regions,
                        label: label.into_reactive(),
                        on_hover: Some(Rc::new(move |over| {
                            over_panel.set(over);
                            if over {
                                generation.replace(generation.get().wrapping_add(1));
                            } else if !over_row.get_untracked() {
                                schedule(false, true);
                            }
                        })),
                        popup_style: menu_surface_style(),
                        backdrop_style: Style::default(),
                    },
                    Rc::new(move || menu_content(props.header, cx.__host(), "header")),
                    Rc::new(move || menu_children(props.children, cx.__host(), "children")),
                    Rc::new(move || menu_content(props.footer, cx.__host(), "footer")),
                )
            })
        },
    ))
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuSubMenuEvent {
    /// The submenu became open or closed.
    #[args(event)]
    OpenChange(bool),
}

/// Standard trigger configuration, including rich decorative content.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DropdownMenuButtonProps {
    /// Accessible name and default visible trigger text.
    pub label: SharedString,
    /// Visual priority of the action.
    #[prop(default)]
    pub variant: ButtonVariant,
    /// Trigger button size.
    #[prop(default)]
    pub size: ButtonSize,
    /// Resting shadow of the trigger button.
    #[prop(default)]
    pub elevation: ButtonElevation,
    /// Prevent activation while exposing the disabled state.
    #[prop(default)]
    pub is_disabled: bool,
    /// Show the trigger loading indicator and block repeat activation.
    #[prop(default)]
    pub is_loading: bool,
    /// Allow another trigger action while a previous action is pending.
    #[prop(default)]
    pub is_interruptible: bool,
    /// Action run by the trigger button after its menu click handler.
    pub click_action: Option<CallbackProp<ButtonClickEvent, Settles>>,
    /// Draw a square icon trigger while keeping its accessible label.
    #[prop(default)]
    pub is_icon_only: bool,
    /// Explicit trigger width in points or a percentage.
    pub width: Option<DefiniteLength>,
    /// Helpful text shown for the trigger.
    pub tooltip: Option<SharedString>,
    /// Destination opened when the action is selected.
    pub href: Option<SharedString>,
    /// Decorative content before the label.
    pub icon: Option<NodeContent>,
    /// Content after the primary text.
    pub end_content: Option<NodeContent>,
    /// The rows or content of this component.
    pub children: Option<NodeContent>,
}

/// State supplied to a custom trigger; menu wiring is native, not DOM handlers.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownMenuTriggerProps {
    /// Stable identifier of this trigger across openings.
    pub id: SharedString,
    /// Stable identifier of the controlled menu panel.
    pub aria_controls: SharedString,
    /// Forward this as ref to the actual custom control for native focus return.
    pub trigger_ref: DropdownMenuTriggerRef,
    /// Controlled menu visibility; takes precedence over the open alias.
    pub is_menu_open: bool,
    /// Whether the associated menu is open.
    pub aria_expanded: bool,
    /// Semantic kind of the associated popup.
    pub aria_haspopup: SharedString,
    /// Handler the custom trigger forwards to open or close its menu.
    pub on_click: DropdownMenuTriggerAction,
}
impl JsValue for DropdownMenuTriggerProps {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DropdownMenuTriggerProps", |types| format!(
            "export interface DropdownMenuTriggerProps {{ id: string; isMenuOpen: boolean; 'aria-expanded': boolean; 'aria-haspopup': string; 'aria-controls': string; ref: (node: ViewRef | null) => void; onClick: {}; }}",
            <DropdownMenuTriggerAction as JsValue>::ts_type(types),
        ))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            id: SharedString::from_js(value.field("id")?.get())?,
            aria_controls: SharedString::from_js(value.field("aria-controls")?.get())?,
            trigger_ref: DropdownMenuTriggerRef::from_js(value.field("ref")?.get())?,
            is_menu_open: bool::from_js(value.field("isMenuOpen")?.get())?,
            aria_expanded: bool::from_js(value.field("aria-expanded")?.get())?,
            aria_haspopup: SharedString::from_js(value.field("aria-haspopup")?.get())?,
            on_click: DropdownMenuTriggerAction::from_js(value.field("onClick")?.get())?,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (key, value) in [
            ("id", self.id.to_js(host)?),
            ("ref", self.trigger_ref.to_js(host)?),
            ("isMenuOpen", self.is_menu_open.to_js(host)?),
            ("aria-expanded", self.aria_expanded.to_js(host)?),
            ("aria-haspopup", self.aria_haspopup.to_js(host)?),
            ("aria-controls", self.aria_controls.to_js(host)?),
            ("onClick", self.on_click.to_js(host)?),
        ] {
            host.set_field(object.get().raw(), key, value.into_raw())?;
        }
        Ok(object)
    }
}

/// A reference callback for the actual control returned by renderTrigger.
#[derive(Clone)]
pub struct DropdownMenuTriggerRef(Rc<TriggerFocus>);
#[derive(Default)]
struct TriggerFocus {
    current: std::cell::RefCell<Option<CallbackProp>>,
    native: std::cell::Cell<Option<ElementRef>>,
    host: std::cell::Cell<Option<NodeId>>,
    closed: std::cell::Cell<bool>,
}
impl DropdownMenuTriggerRef {
    pub(crate) fn new() -> Self {
        let value = Rc::new(TriggerFocus::default());
        let disposed = value.clone();
        cleanup(move || {
            disposed.closed.set(true);
            disposed.current.borrow_mut().take();
            disposed.native.set(None);
            disposed.host.set(None);
        });
        Self(value)
    }
    /// Attach the same native ElementRef placed on a Rust-rendered control.
    pub fn attach(&self, target: ElementRef) {
        if !self.0.closed.get() {
            self.0.native.set(Some(target));
            self.0.host.set(None);
            self.0.current.borrow_mut().take();
        }
    }
    /// Forget a custom control that is no longer mounted.
    pub fn clear(&self) {
        self.0.native.set(None);
        self.0.host.set(None);
        self.0.current.borrow_mut().take();
    }
    pub(crate) fn node_id(&self) -> Option<NodeId> {
        self.0.host.get()
    }
    pub(crate) fn restore(&self, from: ElementRef) {
        if self.0.closed.get() {
            return;
        }
        let target = self.clone();
        // A closed renderer can replace its control. Read the most recent ref
        // after that render, rather than retaining the opening control.
        after_answer(move || {
            if target.0.closed.get() {
                return;
            }
            if let Some(native) = target.0.native.get() {
                native.focus_back(from);
                return;
            }
            let focus = target.0.current.borrow().clone();
            if let Some(focus) = focus {
                spawn(async move {
                    let _ = focus.call(()).await;
                });
            }
        });
    }
}
impl fmt::Debug for DropdownMenuTriggerRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DropdownMenuTriggerRef")
    }
}
impl PartialEq for DropdownMenuTriggerRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl JsValue for DropdownMenuTriggerRef {
    fn ts_type(_: &mut TsTypes) -> String {
        "(node: ViewRef | null) => void".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Err(value.expected("the reference callback provided to renderTrigger"))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let target_ref = self.clone();
        super::callback::export_unary_function(
            host,
            move |target: Option<NativeMenuTriggerTarget>| {
                if !target_ref.0.closed.get() {
                    target_ref.0.native.set(None);
                    target_ref
                        .0
                        .host
                        .set(target.as_ref().and_then(|target| target.1));
                    target_ref.0.current.replace(target.map(|target| target.0));
                }
            },
        )
    }
}

#[doc(hidden)]
pub struct NativeMenuTriggerTarget(CallbackProp, Option<NodeId>);
impl JsValue for NativeMenuTriggerTarget {
    fn ts_type(_: &mut TsTypes) -> String {
        "ViewRef".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let method = value.field("focus")?;
        let target = super::node_content::retain_js_value(value)?.to_js(value.host())?;
        let focus = super::js_method::invoke(method.get(), "bind", vec![target])?;
        Ok(Self(
            CallbackProp::from_js(focus.get())?,
            value.host().node(value.raw()),
        ))
    }
    fn to_js<'a>(&self, _: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        Err(PropError(
            "A trigger target is only accepted from its ref callback".into(),
        ))
    }
}

/// The part of a forwarded click used by the native menu trigger.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DropdownMenuTriggerEvent {
    /// Cancellation requested before forwarding the click.
    #[prop(default)]
    pub default_prevented: bool,
    /// Zero identifies keyboard activation; pointer clicks have positive detail.
    pub detail: Option<f64>,
}

/// A native handler that accepts a forwarded click or a no-argument invocation.
#[derive(Clone)]
pub struct DropdownMenuTriggerAction(Rc<dyn Fn(Option<DropdownMenuTriggerEvent>)>);
impl DropdownMenuTriggerAction {
    pub(crate) fn new(f: impl Fn(Option<DropdownMenuTriggerEvent>) + 'static) -> Self {
        let command = super::callback::UiCommand::new(f);
        Self(Rc::new(move |event| command.send(event)))
    }
    /// Toggle the menu without a forwarded native event.
    pub fn call(&self) {
        self.call_event(None);
    }
    /// Toggle unless the forwarded click has already been cancelled.
    pub fn call_event(&self, event: Option<DropdownMenuTriggerEvent>) {
        if !event.as_ref().is_some_and(|event| event.default_prevented) {
            (self.0)(event);
        }
    }
}
impl fmt::Debug for DropdownMenuTriggerAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DropdownMenuTriggerAction")
    }
}
impl PartialEq for DropdownMenuTriggerAction {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl JsValue for DropdownMenuTriggerAction {
    fn ts_type(_: &mut TsTypes) -> String {
        "(event?: { readonly defaultPrevented?: boolean; readonly detail?: number }) => void".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        let callback: CallbackProp = CallbackProp::from_js(value)?;
        Ok(Self(Rc::new(move |_| {
            let callback = callback.clone();
            spawn(async move {
                let _ = callback.call(()).await;
            });
        })))
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let action = self.clone();
        super::callback::export_unary_function(
            host,
            move |event: Option<DropdownMenuTriggerEvent>| action.call_event(event),
        )
    }
}

/// A data row, divider (`type="divider"`), or section (`type="section"`).
/// Rich node values are mounted as UI through NodeContent, never serialized as JSON.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DropdownMenuOption {
    /// Entry kind: action, divider or a section containing nested entries.
    pub kind: Option<SharedString>,
    /// Stable identity of this entry.
    pub id: Option<SharedString>,
    /// Visible primary content and the source of the accessible name.
    pub label: NodeContent,
    /// Heading naming this group of related actions.
    pub title: Option<SharedString>,
    /// Decorative content before the label.
    pub icon: Option<NodeContent>,
    /// Content after the primary text.
    pub end_content: Option<NodeContent>,
    /// Supporting content below the primary label.
    pub description: Option<NodeContent>,
    /// Prevent activation while exposing the disabled state.
    pub is_disabled: bool,
    /// Visual priority of the action.
    pub variant: DropdownMenuItemVariant,
    /// Whether selecting this row closes its menu.
    pub has_close_on_select: Option<bool>,
    /// Destination opened when the action is selected.
    pub href: Option<SharedString>,
    /// Receives the same cancellable click event as a compound DropdownMenuItem.
    pub on_click: Option<crate::ButtonClickHandler>,
    /// Nested entries in a menu section.
    pub items: Option<Vec<DropdownMenuOption>>,
}

impl JsValue for DropdownMenuOption {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("DropdownMenuOption", |_| {
            include_str!("dropdown_menu_data.d.ts").into()
        })
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if value.kind() != nsh_core::element::JsKind::Object {
            return Err(value.expected("a menu option"));
        }
        fn field<T: JsValue + Default>(value: JsIn<'_>, key: &str) -> Result<T, PropError> {
            let field = value.field(key)?;
            if field.get().is_nullish() {
                return Ok(T::default());
            }
            T::from_js(field.get()).map_err(|error| PropError(format!("`{key}`: {error}")))
        }
        Ok(Self {
            kind: field(value, "type")?,
            id: field(value, "id")?,
            label: field(value, "label")?,
            title: field(value, "title")?,
            icon: field(value, "icon")?,
            end_content: field(value, "endContent")?,
            description: field(value, "description")?,
            is_disabled: field(value, "isDisabled")?,
            variant: field(value, "variant")?,
            has_close_on_select: field(value, "hasCloseOnSelect")?,
            href: field(value, "href")?,
            on_click: field(value, "onClick")?,
            items: field(value, "items")?,
        })
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let object = JsOwned::new(host, host.new_object()?);
        for (name, value) in [
            ("type", self.kind.to_js(host)?),
            ("id", self.id.to_js(host)?),
            ("label", self.label.to_js(host)?),
            ("title", self.title.to_js(host)?),
            ("icon", self.icon.to_js(host)?),
            ("endContent", self.end_content.to_js(host)?),
            ("description", self.description.to_js(host)?),
            ("isDisabled", self.is_disabled.to_js(host)?),
            ("variant", self.variant.to_js(host)?),
            ("hasCloseOnSelect", self.has_close_on_select.to_js(host)?),
            ("href", self.href.to_js(host)?),
            ("onClick", self.on_click.to_js(host)?),
            ("items", self.items.to_js(host)?),
        ] {
            host.set_field(object.get().raw(), name, value.into_raw())?;
        }
        Ok(object)
    }
}

impl DropdownMenuOption {
    pub(crate) fn with_host(mut self, host: NodeId) -> Self {
        self.label = self.label.with_host(host);
        self.icon = self.icon.map(|content| content.with_host(host));
        self.end_content = self.end_content.map(|content| content.with_host(host));
        self.description = self.description.map(|content| content.with_host(host));
        self.items = self
            .items
            .map(|items| items.into_iter().map(|item| item.with_host(host)).collect());
        self
    }
}

fn option_content(
    data: Memo<DropdownMenuOption>,
    field: fn(&DropdownMenuOption) -> NodeContent,
    host: NodeId,
    key: String,
) -> Memo<Option<NodeContent>> {
    let content = computed(move || data.with(field));
    computed(move || {
        let content = content.get();
        let key = key.clone();
        Some(NodeContent::new(move || content.render(host, key.clone())))
    })
}

// A data row is a Rust-created component and has no JavaScript host of its
// own. Keep the parent menu's host and each row's unique key for rich icons.
fn option_icon(
    data: Memo<DropdownMenuOption>,
    host: NodeId,
    key: String,
) -> Memo<Option<NodeContent>> {
    let content = computed(move || data.get().icon);
    computed(move || {
        content.get().map(|content| {
            let key = key.clone();
            NodeContent::new(move || super::icon::render_icon(&content, host, key.clone(), px(16.)))
        })
    })
}

pub(crate) fn render_menu_options(
    items: Rc<dyn Fn() -> Vec<DropdownMenuOption>>,
    host: NodeId,
    on_error: Rc<dyn Fn(SharedString)>,
    path: String,
) -> AnyElement {
    each(
        move || items().into_iter().enumerate().collect::<Vec<_>>(),
        |(index, entry)| match &entry.id {
            Some(id) => format!("id:{}:{id}", id.len()),
            None => format!("index:{index}"),
        },
        move |entry, _| {
            // Each retains the component owner, registration and focus by id.
            // Memoizing the entry excludes its index, so a move does not remount
            // unchanged rich content or rebind its event handlers.
            let identity = entry.with_untracked(|(index, entry)| {
                entry.id.as_ref().map_or_else(
                    || format!("index:{index}"),
                    |id| format!("id:{}:{id}", id.len()),
                )
            });
            let path = format!("{path}/{identity}");
            let data = computed(move || entry.get().1);
            let kind = computed(move || {
                data.with(|entry| {
                    if entry.kind.as_deref() == Some("divider") {
                        0
                    } else if entry.kind.as_deref() == Some("section") {
                        1
                    } else if entry.items.is_some() {
                        2
                    } else {
                        3
                    }
                })
            });
            let on_error = on_error.clone();
            dynamic(move || {
                let path = path.clone();
                let on_error = on_error.clone();
                let content = |field, suffix| {
                    option_content(data, field, host, format!("{path}:{suffix}"))
                };
                match kind.get() {
                    0 => dropdown_menu_divider().into_element(),
                    1 => dropdown_menu_group()
                        .title(content(
                            |entry| {
                                entry
                                    .title
                                    .clone()
                                    .map(NodeContent::from)
                                    .unwrap_or_default()
                            },
                            "title",
                        ))
                        .child(render_menu_options(
                            Rc::new(move || data.get().items.unwrap_or_default()),
                            host,
                            on_error,
                            path,
                        ))
                        .into_element(),
                    2 => dropdown_menu_sub_menu()
                        .label(content(|entry| entry.label.clone(), "label"))
                        .description(content(
                            |entry| entry.description.clone().unwrap_or_default(),
                            "description",
                        ))
                        .icon(option_icon(data, host, format!("{path}:icon")))
                        .end_content(content(
                            |entry| entry.end_content.clone().unwrap_or_default(),
                            "end",
                        ))
                        .is_disabled(move || data.get().is_disabled)
                        .child(render_menu_options(
                            Rc::new(move || data.get().items.unwrap_or_default()),
                            host,
                            on_error,
                            path,
                        ))
                        .into_element(),
                    _ => dropdown_menu_item()
                        .label(content(|entry| entry.label.clone(), "label"))
                        .description(content(
                            |entry| entry.description.clone().unwrap_or_default(),
                            "description",
                        ))
                        .icon(option_icon(data, host, format!("{path}:icon")))
                        .end_content(content(
                            |entry| entry.end_content.clone().unwrap_or_default(),
                            "end",
                        ))
                        .is_disabled(move || data.get().is_disabled)
                        .variant(move || data.get().variant)
                        .has_close_on_select(move || data.get().has_close_on_select.unwrap_or(true))
                        .href(move || data.get().href)
                        .click_handler(move || data.get().on_click)
                        .into_element(),
                }
            })
        },
    )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuCheckboxItemProps {
    /// Visible primary content and the source of the accessible name.
    pub label: Prop<Option<NodeContent>>,
    /// Controlled value identifying the current choice.
    pub value: Prop<bool>,
    /// Supporting content below the primary label.
    pub description: Prop<Option<NodeContent>>,
    /// Decorative content before the label.
    pub icon: Prop<Option<NodeContent>>,
    /// Content after the primary text.
    pub end_content: Prop<Option<NodeContent>>,
    /// Prevent activation while exposing the disabled state.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Checkbox menus stay open by default, allowing multiple choices.
    #[prop(default)]
    pub has_close_on_select: Prop<bool>,
}
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuCheckboxItemEvent {
    /// The selected value requested by the user.
    #[args(event)]
    Change(bool),
}
/// A controlled checkable menu row that stays open by default.
#[component]
pub fn DropdownMenuCheckboxItem(
    props: DropdownMenuCheckboxItemProps,
    cx: Scope<DropdownMenuCheckboxItemEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let (label, label_content) = menu_text(props.label, cx.__host(), "label");
    let (description, description_content) =
        menu_text(props.description, cx.__host(), "description");
    let context = use_context::<MenuSurfaceContext>();
    let chosen = context.clone();
    let activate = move |_| {
        if props.is_disabled.get_untracked() {
            return;
        }
        let close = props.has_close_on_select.get_untracked();
        cx.emit(DropdownMenuCheckboxItemEvent::Change(
            !props.value.get_untracked(),
        ));
        if close && let Some(context) = &chosen {
            context.close(OpenChangeReason::Select);
        }
    };
    let disabled = move || props.is_disabled.get();
    MenuRow::selectable_view(context, label, disabled, activate)
        .role(AccessibilityRole::MenuItemCheckbox)
        .optional_accessibility_description(move || {
            interaction::disabled_accessibility_description(disabled(), None, description.get())
        })
        .accessibility_state(move || AccessibilityState {
            checked: Some(if props.value.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..Default::default()
        })
        .inline_style(move || {
            let s = row_style(StyleRefinement::default(), current_menu_size(), true);
            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
            let s = if disabled() {
                s.opacity(0.5).text_color(theme::text_disabled())
            } else {
                s.text_color(theme::ambient_foreground())
            };
            Style::from(s)
        })
        .hover(move |s| {
            s.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_hover(interaction::transparent_fill())
                }
            })
        })
        .active(move |s| {
            s.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_pressed(interaction::transparent_fill())
                }
            })
        })
        .focus(|s| s.bg(theme::neutral))
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .child(
            crate::checkbox_indicator()
                .state(move || {
                    if props.value.get() {
                        MultiSelectionIndicatorState::Checked
                    } else {
                        MultiSelectionIndicatorState::Unchecked
                    }
                })
                .size(menu_indicator_size)
                .is_disabled(props.is_disabled),
        )
        .child(menu_icon(props.icon, cx.__host(), disabled, || false))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(label_content)
                .child(menu_description_view(description_content)),
        )
        .child(menu_content(props.end_content, cx.__host(), "end"))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuGroupProps {
    /// Heading naming this group of related actions.
    pub title: Prop<Option<NodeContent>>,
    /// The rows or content of this component.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}
/// A titled group of related menu rows.
#[component]
pub fn DropdownMenuGroup(props: DropdownMenuGroupProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let (title, title_content) = menu_text(props.title, cx.__host(), "title");
    view()
        .role(AccessibilityRole::Group)
        .optional_label(title)
        .child(
            menu_row_visibility(view(), use_context::<MenuSurfaceContext>())
                .px(px(8.))
                .py(move || {
                    if props.title.get().is_some() {
                        px(4.)
                    } else {
                        px(0.)
                    }
                })
                .font_weight(FontWeight::NORMAL)
                .text_size(px(12.))
                .line_height(LineHeight::Points(px(16.)))
                .text_color(theme::secondary_foreground)
                .child(title_content),
        )
        .child(menu_children(props.children, cx.__host(), "children"))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioGroupProps {
    /// Controlled value identifying the current choice.
    pub value: Prop<Option<SharedString>>,
    /// Visible primary content and the source of the accessible name.
    pub label: Prop<SharedString>,
    /// Whether selecting this row closes its menu.
    #[prop(default = true)]
    pub has_close_on_select: Prop<bool>,
    /// The rows or content of this component.
    pub children: Prop<NodeContent>,
}
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuRadioGroupEvent {
    /// The selected value requested by the user.
    #[args(event)]
    Change(SharedString),
}
#[derive(Clone, Copy)]
pub(super) struct NotifyOnReselect;
#[derive(Clone, Copy)]
struct RadioContext {
    notify_on_reselect: bool,
    value: Prop<Option<SharedString>>,
    close: Prop<bool>,
    cx: Scope<DropdownMenuRadioGroupEvent>,
}
/// A controlled set of mutually exclusive menu choices.
#[component]
pub fn DropdownMenuRadioGroup(
    props: DropdownMenuRadioGroupProps,
    cx: Scope<DropdownMenuRadioGroupEvent>,
) -> impl IntoElement {
    provide_context(RadioContext {
        notify_on_reselect: use_context::<NotifyOnReselect>().is_some(),
        value: props.value,
        close: props.has_close_on_select,
        cx,
    });
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(menu_children(props.children, cx.__host(), "children"))
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuRadioItemProps {
    /// Controlled value identifying the current choice.
    pub value: Prop<SharedString>,
    /// Visible primary content and the source of the accessible name.
    pub label: Prop<Option<NodeContent>>,
    /// Supporting content below the primary label.
    pub description: Prop<Option<NodeContent>>,
    /// Decorative content before the label.
    pub icon: Prop<Option<NodeContent>>,
    /// Content after the primary text.
    pub end_content: Prop<Option<NodeContent>>,
    /// Prevent activation while exposing the disabled state.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
}
/// One mutually exclusive choice in a DropdownMenuRadioGroup.
#[component]
pub fn DropdownMenuRadioItem(
    props: DropdownMenuRadioItemProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    theme::enable_icon_foreground_inheritance();
    let (label, label_content) = menu_text(props.label, cx.__host(), "label");
    let (description, description_content) =
        menu_text(props.description, cx.__host(), "description");
    let group = use_context::<RadioContext>();
    let context = use_context::<MenuSurfaceContext>();
    let chosen = context.clone();
    let activate = move |_| {
        if props.is_disabled.get_untracked() {
            return;
        }
        let close = group.is_none_or(|group| group.close.get_untracked());
        if let Some(group) = group {
            let value = props.value.get_untracked();
            if group.notify_on_reselect || group.value.get_untracked().as_ref() != Some(&value) {
                group.cx.emit(DropdownMenuRadioGroupEvent::Change(value));
            }
        }
        if close && let Some(context) = &chosen {
            context.close(OpenChangeReason::Select);
        }
    };
    let selected =
        move || group.is_some_and(|group| group.value.get().as_ref() == Some(&props.value.get()));
    let disabled = move || props.is_disabled.get();
    MenuRow::selectable_view(context, label, disabled, activate)
        .role(AccessibilityRole::MenuItemRadio)
        .optional_accessibility_description(move || {
            interaction::disabled_accessibility_description(disabled(), None, description.get())
        })
        .accessibility_state(move || AccessibilityState {
            checked: Some(if selected() {
                Checked::True
            } else {
                Checked::False
            }),
            ..Default::default()
        })
        .inline_style(move || {
            let s = row_style(StyleRefinement::default(), current_menu_size(), true);
            let s = theme::transition_colors(s, theme::MotionSpec::FAST);
            let s = if disabled() {
                s.opacity(0.5).text_color(theme::text_disabled())
            } else {
                s.text_color(theme::ambient_foreground())
            };
            Style::from(s)
        })
        .hover(move |s| {
            s.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_hover(interaction::transparent_fill())
                }
            })
        })
        .active(move |s| {
            s.bg(move || {
                if disabled() {
                    AdaptiveColor::TRANSPARENT
                } else {
                    theme::button_pressed(interaction::transparent_fill())
                }
            })
        })
        .focus(|s| s.bg(theme::neutral))
        .focus_visible(|s| interaction::focus_ring_style(s, FocusRingTone::Accent))
        .child(
            crate::radio_indicator()
                .state(move || {
                    if selected() {
                        SingleSelectionIndicatorState::Checked
                    } else {
                        SingleSelectionIndicatorState::Unchecked
                    }
                })
                .size(menu_indicator_size)
                .is_disabled(props.is_disabled),
        )
        .child(menu_icon(props.icon, cx.__host(), disabled, || false))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(label_content)
                .child(menu_description_view(description_content)),
        )
        .child(menu_content(props.end_content, cx.__host(), "end"))
}

/// Slot content remains real UI; its text supplies menu typeahead and the accessible name.
fn menu_content(content: Prop<Option<NodeContent>>, host: NodeId, key: &'static str) -> AnyElement {
    dynamic(move || content.get().map(|content| content.render(host, key)))
}

fn menu_text(
    slot: Prop<Option<NodeContent>>,
    host: NodeId,
    key: &'static str,
) -> (Signal<Option<SharedString>>, impl IntoElement) {
    let content = element_ref();
    let name = signal(None::<SharedString>);
    let sync = move || {
        spawn(async move {
            let text = content.text_content().await;
            name.set((!text.is_empty()).then(|| text.into()));
        });
    };
    after_answer(sync);
    (
        name,
        view()
            .element_ref(&content)
            .on_layout(move |_: &Bounds<Points>| sync())
            .child(menu_content(slot, host, key)),
    )
}
