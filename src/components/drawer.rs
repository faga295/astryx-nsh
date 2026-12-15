use super::{
    button::ButtonElevation,
    field::{effective_rtl, local},
    interaction,
};
use crate::{
    CallbackProp, CodeBlockLength, DialogHeaderEdgeCompensation, DialogPurpose, NodeContent,
    SpacingStep, theme,
};
use nsh_core::{LineHeight, element::set_timeout, platform::Idiom, prelude::*};
use std::time::Duration;

fn is_desktop() -> bool {
    matches!(idiom(), Idiom::Desktop)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PropEnum)]
pub enum DrawerSide {
    Start,
    #[default]
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, JsObject)]
pub struct DrawerExperimental {
    pub is_full_width_on_mobile: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DrawerProps {
    pub is_open: Prop<bool>,
    pub label: Prop<SharedString>,
    pub children: Prop<Children>,
    #[prop(default)]
    pub side: Prop<DrawerSide>,
    pub width: Prop<Option<CodeBlockLength>>,
    pub experimental: Prop<Option<DrawerExperimental>>,
    #[prop(default = true)]
    pub has_scrim: Prop<bool>,
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    pub padding: Prop<Option<SpacingStep>>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum DrawerEvent {
    #[args(event)]
    OpenChange(bool),
}

/// A controlled side panel, modal with a scrim or non-modal above the page.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get() && props.has_scrim.get()
    });
    super::table::reset_table_context();
    provide_context(None::<super::form_layout::FormDefaults>);
    let padding = move || {
        props
            .padding
            .get()
            .map(SpacingStep::points)
            .unwrap_or_else(|| {
                px(nsh_core::element::tokens()
                    .number("astryx-drawer-padding")
                    .unwrap_or(16.))
            })
    };
    let scroll_ref = element_ref();
    let content_ref = element_ref();
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let pad = computed(padding);
    let zero_border = computed(|| px(0.));
    let container_padding = super::scrollable_area::ContainerPadding::new(
        pad,
        pad,
        pad,
        pad,
        zero_border,
        zero_border,
        Prop::bind(|| None::<NodeContent>),
        content_ref,
        layout_tick,
        scroll_content_height,
    );
    super::scrollable_area::provide_container_padding(container_padding);
    super::list::provide_list_padding(move || pad.get(), move || pad.get());
    nsh_core::element::watch_scroll(
        move || scroll_ref.node(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next = event.content_size.height.0;
            if (scroll_content_height.get_untracked() - next).abs() > 0.5 {
                scroll_content_height.set(next);
                layout_tick.update(|n| *n += 1);
            }
        },
    );
    let active_side = signal(props.side.get_untracked());
    let left = move || (active_side.get() == DrawerSide::Start) != effective_rtl();
    let full_mobile = move || {
        window().width.0 < 640.
            && props
                .experimental
                .get()
                .and_then(|e| e.is_full_width_on_mobile)
                == Some(true)
    };

    // Keep the drawer rendered through exit animation so slide-out and scrim fade play.
    let is_rendered = signal(props.is_open.get_untracked());
    let presented = signal(false);
    let exit_timer = stored(None::<Spawned<()>>);
    effect(move || {
        let open = props.is_open.get();
        if let Some(t) = exit_timer.replace(None) {
            t.cancel();
        }
        if open {
            active_side.set(props.side.get());
            is_rendered.set(true);
            if reduce_motion() && is_desktop() {
                presented.set(true);
            } else {
                presented.set(false);
                after_answer(move || {
                    if props.is_open.get_untracked() {
                        presented.set(true);
                    }
                });
            }
        } else {
            presented.set(false);
            if is_rendered.get_untracked() {
                let exit_ms = if reduce_motion() {
                    if is_desktop() {
                        0.0
                    } else {
                        theme::DURATION_REDUCED_FADE
                    }
                } else {
                    theme::DURATION_MEDIUM
                };
                if exit_ms <= 0.0 {
                    is_rendered.set(false);
                } else {
                    exit_timer.replace(Some(set_timeout(
                        Duration::from_millis(exit_ms as u64),
                        move || {
                            if !props.is_open.get_untracked() {
                                is_rendered.set(false);
                            }
                        },
                    )));
                }
            }
        }
    });

    let cancel = move || {
        if props.is_open.get_untracked() && props.purpose.get_untracked() != DialogPurpose::Required
        {
            cx.emit(DrawerEvent::OpenChange(false));
        }
    };
    let panel = move || {
        let width = move || {
            if full_mobile() {
                window().width.into()
            } else {
                props
                    .width
                    .get()
                    .and_then(|w| w.length())
                    .unwrap_or(px(400.).into())
            }
        };
        view()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .style_with(move |s| {
                let s = ButtonElevation::High.style(s);
                let is_left = left();
                let s = if is_left {
                    s.left(px(0.))
                        .border_r(px(1.))
                        .border_color(theme::border())
                } else {
                    s.right(px(0.))
                        .border_l(px(1.))
                        .border_color(theme::border())
                };
                let is_shown = presented.get();
                let hidden_x = if is_left { -1.0 } else { 1.0 };
                let s = s.pointer_events(if props.is_open.get() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                });
                if reduce_motion() {
                    if is_desktop() {
                        s.transition_none()
                            .translate_x(relative(0.0))
                            .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                    } else {
                        theme::transition_opacity(s, theme::MotionSpec::REDUCED_FADE)
                            .translate_x(relative(0.0))
                            .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                    }
                } else {
                    let spec = if is_shown {
                        theme::MotionSpec::MEDIUM
                    } else {
                        theme::MotionSpec::new(theme::DURATION_MEDIUM, theme::EASE_EXIT)
                    };
                    theme::transition_transform(s, spec)
                        .translate_x(relative(if is_shown { 0.0 } else { hidden_x }))
                }
            })
            .w(width)
            .max_w(move || {
                px(if window().width.0 < 640. && !full_mobile() {
                    (window().width.0 - 56.).max(0.)
                } else {
                    window().width.0
                })
            })
            .bg(theme::surface)
            .text_color(theme::foreground)
            .role(AccessibilityRole::Group)
            .on_press(|| {})
            .focusable(false)
            .child(
                scroll()
                    .element_ref(&scroll_ref)
                    .flex_1()
                    .min_h(px(0.))
                    .child(
                        view()
                            .element_ref(&content_ref)
                            .on_layout(move |_: &Bounds<Points>| {
                                layout_tick.update(|n| *n += 1);
                            })
                            .ps(move || container_padding.inline_start.get())
                            .pe(move || container_padding.inline_end.get())
                            .pt(move || container_padding.effective_block_start.get())
                            .pb(move || container_padding.effective_block_end.get())
                            .child(props.children),
                    ),
            )
    };
    when(
        move || is_rendered.get(),
        move || {
            dynamic(move || {
                let role = move || {
                    if props.has_scrim.get() && props.purpose.get() == DialogPurpose::Required {
                        AccessibilityRole::AlertDialog
                    } else {
                        AccessibilityRole::Dialog
                    }
                };
                if props.has_scrim.get() {
                    nsh_base::dialog()
                        .animation(ModalAnimation::None)
                        .label(props.label)
                        .role(role)
                        .close_on_escape(false)
                        .close_on_backdrop_press(false)
                        .close_on_swipe(false)
                        .on_cancel(cancel)
                        .pointer_events(move || {
                            if props.is_open.get() {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            }
                        })
                        .accessibility_elements_hidden(move || !props.is_open.get())
                        .flex_1()
                        .child(interaction::non_button_pointer_activate(
                            view()
                                .absolute()
                                .inset_0()
                                .accessibility_elements_hidden(true)
                                .pointer_events(move || {
                                    if props.is_open.get() {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    }
                                })
                                .bg(|| {
                                    theme::adaptive(
                                        "astryx-overlay",
                                        AdaptiveColor::new(
                                            rgb(0).opacity(0.5),
                                            rgb(0).opacity(0.8),
                                        ),
                                    )
                                })
                                .style_with(move |s| {
                                    let is_shown = presented.get();
                                    let spec = if is_shown {
                                        theme::MotionSpec::MEDIUM
                                    } else {
                                        theme::MotionSpec::EXIT
                                    };
                                    theme::transition_opacity(s, spec)
                                        .opacity(if is_shown { 1.0_f32 } else { 0.0_f32 })
                                }),
                            || false,
                            move |_: &PressEvent| {
                                if props.is_open.get_untracked()
                                    && props.purpose.get_untracked() == DialogPurpose::Info
                                {
                                    cx.emit(DrawerEvent::OpenChange(false));
                                }
                            },
                        ))
                        .child(panel())
                        .child(announcements.region())
                        .into_element()
                } else {
                    nsh_core::element::overlay()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::BoxNone)
                        .accessibility_elements_hidden(move || !props.is_open.get())
                        .label(props.label)
                        .role(role)
                        .on_cancel(cancel)
                        .child(panel())
                        .into_element()
                }
            })
        },
    )
}

fn is_renderable_header_slot(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(value) => !value.is_empty(),
        _ => true,
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct DrawerHeaderProps {
    pub title: Prop<NodeContent>,
    pub subtitle: Prop<Option<NodeContent>>,
    pub start_content: Prop<Option<NodeContent>>,
    pub end_content: Prop<Option<NodeContent>>,
    pub end_content_edge_compensation: Prop<Option<DialogHeaderEdgeCompensation>>,
    pub has_divider: Prop<Option<bool>>,
    pub on_open_change: Prop<Option<CallbackProp<bool>>>,
}

/// Name a drawer section and optionally provide an explicit close action.
/// Unlike `DialogHeader`, does not move focus on mount or rename a parent dialog.
#[component]
pub fn DrawerHeader(props: DrawerHeaderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let in_layout = super::layout::direct_layout_padding().is_some();
    let has_start = move || {
        props
            .start_content
            .get()
            .as_ref()
            .is_some_and(is_renderable_header_slot)
    };
    let has_end = move || {
        props
            .end_content
            .get()
            .as_ref()
            .is_some_and(is_renderable_header_slot)
    };
    let has_subtitle = move || {
        props
            .subtitle
            .get()
            .as_ref()
            .is_some_and(is_renderable_header_slot)
    };
    let host = cx.__host();
    let row = move || {
        view()
            .flex_row()
            .items_start()
            .gap(px(12.))
            .flex_shrink_0()
            .style_with(move |style| {
                if !in_layout && props.has_divider.get() == Some(true) {
                    style
                        .pb(px(16.))
                        .border_b(px(1.))
                        .border_color(theme::border)
                } else {
                    style
                }
            })
            .child(when(has_start, move || {
                NodeContent::place(
                    props.start_content,
                    host,
                    "drawer-header:start_content",
                    |slot| slot.flex_shrink_0(),
                )
            }))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(NodeContent::place(
                        Prop::bind(move || Some(props.title.get())),
                        host,
                        "drawer-header:title",
                        |slot| {
                            slot.role(AccessibilityRole::Header)
                                .accessibility_level(2)
                                .text_size(px(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                    ))
                    .child(when(has_subtitle, move || {
                        NodeContent::place(
                            props.subtitle,
                            host,
                            "drawer-header:subtitle",
                            |slot| {
                                slot.text_size(px(12.))
                                    .line_height(LineHeight::Points(px(20.)))
                                    .text_color(theme::secondary_foreground)
                            },
                        )
                    })),
            )
            .child(when(
                move || has_end() || props.on_open_change.get().is_some(),
                move || {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .flex_shrink_0()
                        .style_with(move |mut style| {
                            let close = props.on_open_change.get().is_some();
                            let compensation = props
                                .end_content_edge_compensation
                                .get()
                                .or_else(|| close.then_some(DialogHeaderEdgeCompensation::All));
                            if matches!(
                                compensation,
                                Some(
                                    DialogHeaderEdgeCompensation::Inline
                                        | DialogHeaderEdgeCompensation::All
                                )
                            ) {
                                style = if effective_rtl() {
                                    style.ml(px(-8.))
                                } else {
                                    style.mr(px(-8.))
                                };
                            }
                            if matches!(
                                compensation,
                                Some(
                                    DialogHeaderEdgeCompensation::Block
                                        | DialogHeaderEdgeCompensation::All
                                )
                            ) {
                                style = style.my(px(-8.));
                            }
                            style
                        })
                        .child(when(has_end, move || {
                            NodeContent::place(
                                props.end_content,
                                host,
                                "drawer-header:end_content",
                                |slot| slot,
                            )
                        }))
                        .child(when(
                            move || props.on_open_change.get().is_some(),
                            move || {
                                crate::button(move || local("Close", "关闭"))
                                    .tooltip(move || Some(SharedString::from(local("Close", "关闭"))))
                                    .is_icon_only(true)
                                    .variant(crate::ButtonVariant::Ghost)
                                    .icon(NodeContent::new(|| crate::icon("close")))
                                    .on_click(move || {
                                        if let Some(callback) = props.on_open_change.get_untracked()
                                        {
                                            spawn(async move {
                                                let _ = callback.call(false).await;
                                            });
                                        }
                                    })
                            },
                        ))
                },
            ))
    };
    if in_layout {
        crate::layout_header()
            .has_divider(props.has_divider)
            .padding_block_end(move || {
                (props.has_divider.get() == Some(false)).then_some(SpacingStep::from(0.))
            })
            .children(Some(NodeContent::new(row)))
            .into_element()
    } else {
        row().into_element()
    }
}
