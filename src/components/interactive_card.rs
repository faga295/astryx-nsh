use super::{
    card::{card_content_viewport, card_surface},
    field::local,
    indicator::{IndicatorSize, MultiSelectionIndicatorState, SingleSelectionIndicatorState},
    interaction::{self, DisabledTabStop, FocusRingTone},
    link::{LinkClick, LinkRenderHost, LinkRenderProps, anchor_rel},
    selectable_card::{SelectableCardGroupType, use_selectable_card_group},
};
use crate::{
    ButtonClickEvent, ButtonClickHandler, ButtonElevation, CardVariant, CodeBlockLength,
    ContentRenderer, LinkComponentType, LinkDestination, NodeContent, SpacingStep, theme,
};
use nsh_core::{
    AccessibilityState, Checked, PointerEvents, element::open_url, keymap::Keystroke,
    open_url::check_url, prelude::*,
};
use std::rc::Rc;

fn overlay_hover() -> AdaptiveColor {
    theme::button_hover(interaction::transparent_fill())
}

fn overlay_pressed() -> AdaptiveColor {
    theme::button_pressed(interaction::transparent_fill())
}

fn selectable_card_keys() -> KeyCapture {
    KeyCapture::keys(
        ["space", "enter", "shift+space", "shift+enter"]
            .map(|k| Keystroke::parse_with(k, false).expect("valid activation key")),
    )
}

fn clickable_card_keys(is_link: bool) -> KeyCapture {
    if is_link {
        KeyCapture::keys(
            ["enter", "shift+enter"]
                .map(|k| Keystroke::parse_with(k, false).expect("valid activation key")),
        )
    } else {
        selectable_card_keys()
    }
}

fn hover_press_overlay(
    hovered: Signal<bool>,
    pressed: Signal<bool>,
    disabled: Memo<bool>,
) -> View {
    view()
        .absolute()
        .top(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .left(px(0.))
        .rounded(move || theme::radius_container())
        .pointer_events(PointerEvents::None)
        .style_with(move |s| {
            let bg = if disabled.get() {
                interaction::transparent_fill()
            } else if pressed.get() {
                overlay_pressed()
            } else if hovered.get() {
                overlay_hover()
            } else {
                interaction::transparent_fill()
            };
            theme::transition_colors(s, theme::MotionSpec::FAST).bg(bg)
        })
}

macro_rules! card_props {
    ($name:ident, $($extra:tt)*) => {
        #[derive(Debug, Clone, PartialEq, Props)]
        pub struct $name {
            pub label: Prop<SharedString>,
            pub children: Prop<Option<NodeContent>>,
            pub padding: Prop<Option<SpacingStep>>,
            #[prop(default)] pub variant: Prop<CardVariant>,
            #[prop(default)] pub elevation: Prop<ButtonElevation>,
            pub width: Prop<Option<CodeBlockLength>>,
            pub height: Prop<Option<CodeBlockLength>>,
            pub max_width: Prop<Option<CodeBlockLength>>,
            #[prop(default)] pub is_disabled: Prop<bool>,
            $($extra)*
        }
        impl $name {
            fn surface(
                &self,
                hovered: Signal<bool>,
                pressed: Signal<bool>,
                proxy_focused: Signal<bool>,
                host: nsh_core::NodeId,
                disabled: Memo<bool>,
            ) -> (View, AnyElement) {
                super::app_shell::reset_app_shell_top_nav_slot();
                let scroll_ref = element_ref();
                let content_ref = element_ref();
                let layout_tick = signal(0_u64);
                let scroll_content_height = signal(0_f32);
                let (root, padding) = card_surface(
                    self.padding,
                    self.variant,
                    self.elevation,
                    self.children,
                    content_ref,
                    layout_tick,
                    scroll_content_height,
                    false,
                );
                let (width, height, max_width) = (self.width, self.height, self.max_width);
                let fixed = computed(move || height.get().and_then(|v| v.length()).is_some());
                let content = card_content_viewport(
                    fixed,
                    scroll_ref,
                    content_ref,
                    scroll_content_height,
                    layout_tick,
                    padding,
                    self.children,
                    host,
                    true,
                );
                let root = interaction::interactive_cursor(root.relative(), move || !disabled.get())
                    .style_with(move |mut s| {
                        if let Some(v) = width.get().and_then(|v| v.length()) {
                            s = s.w(v);
                        }
                        if let Some(v) = height.get().and_then(|v| v.length()) {
                            s = s.h(v);
                        }
                        if let Some(v) = max_width.get().and_then(|v| v.length()) {
                            s = s.max_w(v);
                        }
                        if proxy_focused.get() {
                            s = interaction::focus_ring_style(s, FocusRingTone::Accent);
                        }
                        s
                    })
                    .style_when(disabled, |s| s.opacity(0.5))
                    .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| {
                        hovered.set(false);
                        pressed.set(false);
                    })
                    .on_press_down(move |_: &PressEvent| {
                        if !disabled.get_untracked() {
                            pressed.set(true);
                        }
                    })
                    .on_press_up(move |_: &PressEvent| pressed.set(false));
                (root, content)
            }
        }
    }
}

/// Props passed to a custom `SelectableCard` `renderIndicator` renderer.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct SelectableCardIndicatorRequest {
    pub state: SingleSelectionIndicatorState,
    pub is_disabled: bool,
    pub input_type: SharedString,
}

#[derive(Clone, Debug, PartialEq, Props)]
struct LabelFieldScopeProps {
    content: Prop<Option<NodeContent>>,
}

#[component]
fn LabelFieldScope(props: LabelFieldScopeProps) -> impl IntoElement {
    super::selectable_card::provide_label_field_host(true);
    match props.content.get_untracked() {
        Some(NodeContent::Native(render)) => render(),
        _ => view().into_element(),
    }
}

/// Internal scope component establishing `LabelFieldHostContext` across JS slot boundaries.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct LabelFieldHostProps {
    pub children: Prop<Option<NodeContent>>,
}

#[component]
pub fn LabelFieldHost(props: LabelFieldHostProps, cx: Scope<NoEvent>) -> impl IntoElement {
    super::selectable_card::provide_label_field_host(true);
    let host = cx.__host();
    dynamic(move || {
        props
            .children
            .get()
            .map(|node| node.render(host, "children"))
    })
}

fn is_renderable_slot(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(s) => !s.is_empty(),
        _ => true,
    }
}

card_props!(SelectableCardProps,
    #[prop(default)] pub is_selected: Prop<bool>,
    pub value: Prop<Option<SharedString>>,
    pub label_field: Prop<Option<NodeContent>>,
    pub render_indicator: Prop<Option<ContentRenderer<SelectableCardIndicatorRequest>>>,
);
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectableCardEvent {
    #[args(event)]
    Change(bool),
}

#[component]
pub fn SelectableCard(
    props: SelectableCardProps,
    cx: Scope<SelectableCardEvent>,
) -> impl IntoElement {
    let hovered = signal(false);
    let pressed = signal(false);
    let space_held = signal(false);
    let proxy_focused = signal(false);
    let group = use_selectable_card_group();
    let node = element_ref();
    let selected_group = group.clone();
    let selected = computed(move || {
        if let (Some(ctx), Some(value)) = (selected_group.as_ref(), props.value.get()) {
            ctx.is_selected(value.as_ref())
        } else {
            props.is_selected.get()
        }
    });
    let is_member = computed(move || props.value.get().is_some());
    let disabled_group = group.clone();
    let disabled = computed(move || {
        props.is_disabled.get()
            || (is_member.get()
                && disabled_group
                    .as_ref()
                    .is_some_and(|ctx| ctx.is_disabled.get()))
    });
    let radio_group = group.clone();
    let is_radio = computed(move || {
        is_member.get()
            && radio_group
                .as_ref()
                .is_some_and(|ctx| ctx.kind.get() != SelectableCardGroupType::Multiple)
    });
    let member_key = group
        .as_ref()
        .map(|ctx| ctx.register(node, props.value, selected, disabled));
    let value_prop = props.value;
    let activate: Rc<dyn Fn(bool, bool)> = {
        let group = group.clone();
        let node = node;
        let selected = selected;
        let disabled = disabled;
        let signal_emit = cx;
        Rc::new(move |allow_clear: bool, focus_self: bool| {
            if disabled.get_untracked() {
                return;
            }
            if let (Some(ctx), Some(value)) = (group.as_ref(), value_prop.get_untracked()) {
                if focus_self
                    && let Some(key) = member_key
                {
                    ctx.focus(key);
                }
                ctx.activate(value.as_ref(), allow_clear);
                if focus_self {
                    after_answer(move || node.focus());
                }
            } else {
                signal_emit.emit(SelectableCardEvent::Change(!selected.get_untracked()));
            }
        })
    };
    let stop_group = group.clone();
    let is_stop = move || match (stop_group.as_ref(), member_key) {
        (Some(ctx), Some(key)) if is_member.get() && !ctx.is_multiple() => {
            ctx.tab_stop.get() == Some(key)
        }
        _ => true,
    };
    let enter_activate = activate.clone();
    effect(move || {
        if !proxy_focused.get() {
            return;
        }
        // Enter activates without clearing a clearable radio card; Space is
        // handled by guarded_key_down/on_key_up below so holding Space shows
        // pressed feedback and never auto-repeats.
        for key in ["enter", "shift+enter"] {
            let enter_activate = enter_activate.clone();
            on_key_with(
                key,
                KeyOptions {
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    if disabled.get_untracked() {
                        return;
                    }
                    enter_activate(false, false);
                },
            );
        }
    });
    let focus_group = group.clone();
    let blur_group = group.clone();
    let pointer_activate = activate.clone();
    let space_activate = activate.clone();
    let label_field_activate = activate.clone();

    let base = view()
        .element_ref(&node)
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .w(px(1.))
        .h(px(1.))
        .overflow_hidden()
        .opacity(0.)
        .role(move || {
            if is_radio.get() {
                AccessibilityRole::Radio
            } else {
                AccessibilityRole::Checkbox
            }
        })
        .label(props.label)
        .optional_accessibility_description(move || {
            interaction::disabled_accessibility_description(disabled.get(), None, None)
        })
        .accessibility_state(move || AccessibilityState {
            checked: Some(if selected.get() {
                Checked::True
            } else {
                Checked::False
            }),
            ..Default::default()
        })
        .on_focus(move || {
            proxy_focused.set(true);
            if is_member.get()
                && let (Some(ctx), Some(key)) = (focus_group.as_ref(), member_key)
            {
                ctx.focus(key);
            }
        })
        .on_blur(move || {
            proxy_focused.set(false);
            if space_held.get_untracked() {
                space_held.set(false);
                pressed.set(false);
            }
            if is_member.get()
                && let (Some(ctx), Some(key)) = (blur_group.as_ref(), member_key)
            {
                ctx.blur(key);
            }
        });

    let proxy = interaction::guarded_key_down(
        interaction::guarded_press(
            interaction::apply_disabled_contract_with_keys(
                base,
                move || disabled.get(),
                DisabledTabStop::Focusable,
                selectable_card_keys,
            )
            .focusable(is_stop),
            move || disabled.get(),
            move |_| activate(true, true),
        )
        .on_key_up(move |event: &KeyEvent| {
            if event.key == " " && space_held.get_untracked() {
                space_held.set(false);
                pressed.set(false);
                if !disabled.get_untracked() {
                    space_activate(true, false);
                }
            }
        }),
        move || disabled.get(),
        move |event: &KeyEvent| {
            if event.key == " "
                && !event.repeat
                && !event.modifiers.ctrl
                && !event.modifiers.alt
                && !event.modifiers.cmd
            {
                space_held.set(true);
                pressed.set(true);
            }
        },
    );

    let host = cx.__host();
    let has_label_field = computed(move || {
        props
            .label_field
            .get()
            .as_ref()
            .is_some_and(is_renderable_slot)
    });
    let has_children = computed(move || {
        props
            .children
            .get()
            .as_ref()
            .is_some_and(is_renderable_slot)
    });
    let (root, body_content) = props.surface(hovered, pressed, proxy_focused, host, disabled);
    let indicator_view = move || -> AnyElement {
        if let Some(renderer) = props.render_indicator.get() {
            let state = if selected.get() {
                SingleSelectionIndicatorState::Checked
            } else {
                SingleSelectionIndicatorState::Unchecked
            };
            let input_type = if is_radio.get() { "radio" } else { "checkbox" };
            return renderer
                .render_snapshot(
                    host,
                    "selectable-card-indicator".into(),
                    SelectableCardIndicatorRequest {
                        state,
                        is_disabled: disabled.get(),
                        input_type: SharedString::new_static(input_type),
                    },
                )
                .into_element();
        }
        if is_radio.get() {
            crate::radio_indicator()
                .state(move || {
                    if selected.get() {
                        SingleSelectionIndicatorState::Checked
                    } else {
                        SingleSelectionIndicatorState::Unchecked
                    }
                })
                .size(IndicatorSize::Md)
                .is_disabled(move || disabled.get())
                .into_element()
        } else {
            crate::checkbox_indicator()
                .state(move || {
                    if selected.get() {
                        MultiSelectionIndicatorState::Checked
                    } else {
                        MultiSelectionIndicatorState::Unchecked
                    }
                })
                .size(IndicatorSize::Md)
                .is_disabled(move || disabled.get())
                .into_element()
        }
    };
    let inner_content = view()
        .flex_1()
        .min_w(px(0.))
        .child(when(has_label_field, move || {
            let field_node = element_ref();
            let field_activate = label_field_activate.clone();
            field_node.on_focus_in(move || {
                if !selected.get_untracked() && !disabled.get_untracked() {
                    field_activate(false, false);
                }
            });
            view()
                .element_ref(&field_node)
                .pointer_events(PointerEvents::Auto)
                .min_w(px(0.))
                .child(label_field_scope().content(Some(NodeContent::new(move || {
                    dynamic(move || {
                        props
                            .label_field
                            .get()
                            .map(|node| node.render(host, "label-field"))
                    })
                    .into_element()
                }))))
        }))
        .child(
            view()
                .min_w(px(0.))
                .style_when(
                    move || has_label_field.get() && !has_children.get(),
                    |s| s.hidden(),
                )
                .child(body_content),
        );
    let content = view()
        .flex_row()
        .items_start()
        .gap(px(8.))
        .min_w(px(0.))
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .flex_shrink_0()
                .min_w(px(24.))
                .min_h(px(24.))
                .items_center()
                .justify_center()
                .accessibility_elements_hidden(true)
                .child(dynamic(indicator_view)),
        )
        .child(inner_content);
    let card = interaction::non_button_pointer_activate(root, move || disabled.get(), move |_| {
        pointer_activate(true, true)
    });
    card.style_with(move |s| {
        let s = theme::transition_surface(s, theme::MotionSpec::FAST);
        if selected.get() {
            let ring = props.variant.get().selected_border();
            s.border_color(ring).inset_ring(px(2.)).inset_ring_color(ring)
        } else {
            s
        }
    })
    .style_when(move || disabled.get(), |s| s.opacity(0.5).cursor(Cursor::Default))
    .child(proxy)
    .child(content)
    .child(hover_press_overlay(hovered, pressed, disabled))
}

card_props!(ClickableCardProps,
    pub href: Prop<Option<SharedString>>,
    pub target: Prop<Option<SharedString>>,
    #[prop(rename="onClick")] pub click_handler: Prop<Option<ButtonClickHandler>>,
);

#[component]
pub fn ClickableCard(props: ClickableCardProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let hovered = signal(false);
    let pressed = signal(false);
    let space_held = signal(false);
    let proxy_focused = signal(false);
    let disabled = move || props.is_disabled.get();
    let surface_disabled = computed(move || props.is_disabled.get());
    let destination = computed(move || props.href.get().filter(|v| super::valid_destination(v)));
    let opens_new_tab = computed(move || {
        destination.get().is_some()
            && props
                .target
                .get()
                .as_deref()
                .is_some_and(|t| t.eq_ignore_ascii_case("_blank"))
    });
    let fire = move |press: PressEvent| {
        if props.is_disabled.get_untracked() {
            return;
        }
        activate_with_target(
            press,
            props.click_handler.get_untracked(),
            destination.get_untracked(),
            props.target.get_untracked(),
        );
    };

    let router = computed(move || {
        if disabled() || destination.get().is_none() {
            return None;
        }
        match crate::use_link_component(None) {
            LinkComponentType::Custom(renderer) => Some(renderer),
            LinkComponentType::Anchor => None,
        }
    });
    let render_host = if cx.__host() != 0 {
        cx.__host()
    } else {
        use_context::<LinkRenderHost>().map_or(cx.__host(), |h| h.0)
    };
    let proxy = dynamic(move || {
        if let Some(renderer) = router.get()
            && let Some(href) = destination.get()
        {
            let target = props.target.get();
            let rel = anchor_rel(target.as_deref(), None);
            let link_dest = LinkDestination::Path(href);
            let custom_proxy_ref = element_ref();
            custom_proxy_ref.on_focus_in(move || proxy_focused.set(true));
            custom_proxy_ref.on_focus_out(move || proxy_focused.set(false));
            cleanup(move || proxy_focused.set(false));
            return view()
                .element_ref(&custom_proxy_ref)
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .w(px(1.))
                .h(px(1.))
                .overflow_hidden()
                .opacity(0.)
                .child(renderer.render_snapshot(
                    render_host,
                    "clickable-card-link".into(),
                    LinkRenderProps {
                        to: Some(link_dest.clone()),
                        href: Some(link_dest),
                        target,
                        rel,
                        download: None,
                        referrer_policy: None,
                        label: Some(props.label.get()),
                        children: NodeContent::Empty,
                        on_click: props.click_handler.get().map(LinkClick::Caller),
                        is_disabled: false,
                        is_loading: false,
                        is_external_link: opens_new_tab.get(),
                        has_underline: false,
                        new_tab_label: None,
                        is_standalone: false,
                        tooltip: None,
                        text_type: crate::LinkTextType::default(),
                        display: crate::TextDisplay::Inline,
                        max_lines: 0,
                        color: None,
                        size: None,
                        weight: None,
                    },
                ))
                .into_element();
        }
        cleanup(move || proxy_focused.set(false));
        interaction::guarded_key_down(
            interaction::guarded_press(
                interaction::apply_disabled_contract_with_keys(
                    view()
                        .absolute()
                        .top(px(0.))
                        .left(px(0.))
                        .w(px(1.))
                        .h(px(1.))
                        .overflow_hidden()
                        .opacity(0.)
                        .role(move || {
                            if destination.get().is_some() {
                                AccessibilityRole::Link
                            } else {
                                AccessibilityRole::Button
                            }
                        })
                        .label(props.label)
                        .optional_accessibility_description(move || {
                            let base = opens_new_tab.get().then(|| {
                                SharedString::new_static(local(
                                    "Opens in new tab",
                                    "在新标签页中打开",
                                ))
                            });
                            interaction::disabled_accessibility_description(disabled(), None, base)
                        })
                        .__link_href(move || {
                            if disabled() {
                                None
                            } else {
                                destination.get()
                            }
                        })
                        .on_focus(move || proxy_focused.set(true))
                        .on_blur(move || {
                            proxy_focused.set(false);
                            if space_held.get_untracked() {
                                space_held.set(false);
                                pressed.set(false);
                            }
                        }),
                    disabled,
                    DisabledTabStop::Focusable,
                    move || clickable_card_keys(destination.get().is_some()),
                ),
                disabled,
                move |press: &PressEvent| fire(*press),
            )
            .on_key_up(move |event: &KeyEvent| {
                let is_link = destination.get_untracked().is_some();
                if !is_link && event.key == " " && space_held.get_untracked() {
                    space_held.set(false);
                    pressed.set(false);
                    if !disabled() {
                        fire(PressEvent::default());
                    }
                }
            }),
            disabled,
            move |event: &KeyEvent| {
                if event.repeat {
                    return;
                }
                let key = event.key.as_ref();
                let is_link = destination.get_untracked().is_some();
                if key == "Enter" {
                    fire(PressEvent::default());
                } else if !is_link
                    && key == " "
                    && !event.modifiers.ctrl
                    && !event.modifiers.alt
                    && !event.modifiers.cmd
                {
                    space_held.set(true);
                    pressed.set(true);
                }
            },
        )
        .into_element()
    });

    let (root, content) = props
        .surface(hovered, pressed, proxy_focused, cx.__host(), surface_disabled);
    let card = interaction::non_button_pointer_activate(root, disabled, move |press| fire(*press));
    card.style_with(move |s| {
        let s = theme::transition_colors(s, theme::MotionSpec::FAST);
        if props.variant.get() == CardVariant::Default && hovered.get() && !disabled() {
            s.border_color(theme::border_emphasized())
        } else {
            s
        }
    })
    .child(proxy)
    .child(content)
    .child(hover_press_overlay(hovered, pressed, surface_disabled))
}

pub(super) fn activate(
    press: PressEvent,
    handler: Option<ButtonClickHandler>,
    href: Option<SharedString>,
) {
    activate_with_target(press, handler, href, None);
}

fn activate_with_target(
    press: PressEvent,
    handler: Option<ButtonClickHandler>,
    href: Option<SharedString>,
    target: Option<SharedString>,
) {
    let event = ButtonClickEvent::new(press);
    let handler = handler.map(|h| event.dispatch_to(&h));
    spawn(async move {
        if let Some(handler) = handler
            && handler.await.is_err()
        {
            return;
        }
        if !event.action_prevented()
            && let Some(href) = href
            && check_url(&href).is_ok()
        {
            let _ = target;
            drop(open_url(href.to_string()));
        }
    });
}
