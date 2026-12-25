use super::{button::ButtonElevation, callback::CallbackProp, field::{effective_rtl, local}, interaction};
use crate::{NodeContent, SpacingStep, theme};
use nsh_core::{
    LineHeight,
    element::watch_scroll,
    prelude::*,
};

/// Internal context letting `AlertDialog` associate its description element with
/// the enclosing `Dialog` via `aria-describedby` without adding public props.
#[derive(Clone, Copy)]
pub(crate) struct DialogDescriptionTarget(pub ElementRef);

/// Internal motion override for touch `AlertDialog` (scale 1.2 -> 1 on enter,
/// opacity fade out on exit while kept presented).
#[derive(Clone, Copy)]
pub(crate) struct DialogTouchMotion {
    pub is_open: Memo<bool>,
}

// At the ends of an HTML dialog, native Tab traversal may enter the browser chrome.
pub(crate) fn focus_guard(redirect: impl Fn() + 'static) -> View {
    view()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .size(px(1.))
        .opacity(0.)
        .focusable(true)
        .on_focus(redirect)
}

/// Which automatic dismissal gestures a dialog accepts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogPurpose {
    Required,
    Form,
    #[default]
    Info,
}

/// A centered surface or one occupying the complete viewport.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogVariant {
    #[default]
    Standard,
    Fullscreen,
}

/// Optional logical offsets of a standard dialog in its viewport.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DialogPosition {
    /// Offset from the viewport top.
    pub top: Option<DefiniteLength>,
    /// Offset from the viewport bottom.
    pub bottom: Option<DefiniteLength>,
    /// Offset from the logical inline start.
    pub start: Option<DefiniteLength>,
    /// Offset from the logical inline end.
    pub end: Option<DefiniteLength>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Optional built-in heading, retained for existing NSH applications.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Visibility controlled by the application.
    pub is_open: Prop<Option<bool>>,
    /// Compatibility alias for isOpen.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Render without a modal, backdrop, autofocus or Escape handling.
    #[prop(default)]
    pub is_inline: Prop<bool>,
    /// Defaults to info: outside press and Escape both request closing.
    #[prop(default)]
    pub purpose: Prop<DialogPurpose>,
    /// Compatibility override for backdrop dismissal; purpose=required always wins.
    pub dismiss_on_backdrop: Prop<Option<bool>>,
    /// Width in points or a percentage. Defaults to 400 points.
    pub width: Prop<Option<DefiniteLength>>,
    /// Maximum height. Defaults to 75% of the viewport.
    pub max_height: Prop<Option<DefiniteLength>>,
    /// Optional viewport offsets, ignored for fullscreen dialogs.
    pub position: Prop<Option<DialogPosition>>,
    /// Centered standard surface or fullscreen layout.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// Padding on the shared spacing scale; defaults to 4 (16 points).
    pub padding: Prop<Option<SpacingStep>>,
    /// Accessible name when the optional built-in title is not used.
    pub label: Prop<Option<SharedString>>,
    /// Accessibility role override (defaults to `dialog` when modal, `group` when inline).
    pub role: Prop<Option<AccessibilityRole>>,
    /// Dialog content, including an optional DialogHeader.
    #[prop(default)]
    pub children: Prop<NodeContent>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// The owner accepts the close request by updating isOpen.
    #[args(event)]
    OpenChange(bool),
    /// Compatibility notification for existing applications.
    Dismiss,
}

fn permits_backdrop(purpose: DialogPurpose, legacy: Option<bool>) -> bool {
    purpose == DialogPurpose::Info && legacy.unwrap_or(true)
}

/// A controlled modal following Astryx's purpose-dependent dismissal policy.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let announcements = super::announcements::Announcements::provide_modal(move || {
        props.is_open.get().unwrap_or_else(|| props.open.get()) && !props.is_inline.get()
    });
    super::table::reset_table_context();
    super::app_shell::reset_app_shell_top_nav_slot();
    provide_context(None::<super::form_layout::FormDefaults>);
    let header_name = signal(None::<SharedString>);
    provide_context(DialogContext {
        is_inline: props.is_inline,
        name: header_name,
    });
    let safe_insets = move || {
        if props.variant.get() == DialogVariant::Fullscreen && props.padding.get().is_none() {
            cx.insets()
        } else {
            Edges::default()
        }
    };
    let desc_target = use_context::<DialogDescriptionTarget>();
    let touch_motion = use_context::<DialogTouchMotion>();
    let is_open = move || props.is_open.get().unwrap_or_else(|| props.open.get());
    let presence = theme::LayerPresence::new(
        move || is_open() && !props.is_inline.get(),
        theme::DURATION_EXIT,
        false,
    );
    let closing = move || !is_open() && presence.rendered.get();
    let inline_padding = move |start: bool| {
        let padding = props
            .padding
            .get()
            .unwrap_or(SpacingStep::from(4.))
            .points();
        let insets = safe_insets();
        let inset = if start != effective_rtl() {
            insets.left
        } else {
            insets.right
        };
        px((padding.0 - inset.0).max(0.))
    };
    let block_padding = move |top: bool| {
        let padding = props
            .padding
            .get()
            .unwrap_or(SpacingStep::from(4.))
            .points();
        let insets = safe_insets();
        let inset = if top { insets.top } else { insets.bottom };
        px((padding.0 - inset.0).max(0.))
    };
    let content_ref = element_ref();
    let scroll_ref = element_ref();
    let layout_tick = signal(0_u64);
    let scroll_content_height = signal(0_f32);
    let inline_start = computed(move || inline_padding(true));
    let inline_end = computed(move || inline_padding(false));
    let block_start = computed(move || {
        if !props.title.get().is_empty() {
            px(0.)
        } else {
            block_padding(true)
        }
    });
    let block_end = computed(move || block_padding(false));
    let zero_border = computed(|| px(0.));
    let container_padding = super::scrollable_area::ContainerPadding::new(
        inline_start,
        inline_end,
        block_start,
        block_end,
        zero_border,
        zero_border,
        Prop::bind(move || Some(props.children.get())),
        content_ref,
        layout_tick,
        scroll_content_height,
    );
    super::scrollable_area::provide_container_padding(container_padding);
    super::list::provide_list_padding(move || inline_start.get(), move || inline_end.get());
    watch_scroll(
        move || scroll_ref.node(),
        move |event: &nsh_core::element::ScrollEvent| {
            let next = event.content_size.height.0;
            if (scroll_content_height.get_untracked() - next).abs() > 0.5 {
                scroll_content_height.set(next);
                layout_tick.update(|n| *n += 1);
            }
        },
    );
    let dismiss = move || {
        cx.emit(DialogEvent::OpenChange(false));
        cx.emit(DialogEvent::Dismiss);
    };
    when(
        move || {
            if props.is_inline.get() {
                is_open()
            } else {
                presence.rendered.get()
            }
        },
        move || {
            let desktop = is_desktop();
            let dir_offset = signal((0.0_f32, 16.0_f32));
            if !props.is_inline.get_untracked() {
                if let Some(opener) = super::search_handles::focused_opener() {
                    spawn(async move {
                        if let Some(m) = opener.measure().await {
                            let win = window();
                            let cx_pt = m.page.x.0 + m.frame.size.width.0 * 0.5;
                            let cy_pt = m.page.y.0 + m.frame.size.height.0 * 0.5;
                            let dx = cx_pt - win.width.0 * 0.5;
                            let dy = cy_pt - win.height.0 * 0.5;
                            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                            dir_offset.set((
                                (dx / dist * 16.0).round(),
                                (dy / dist * 16.0).round(),
                            ));
                        }
                    });
                }
            }
            let is_exiting_touch = move || touch_motion.is_some_and(|m| !m.is_open.get());
            let is_visible_phase = move || presence.entered.get() && !is_exiting_touch();
            let card = move || {
                view()
                    .on_press(|| {})
                    .pointer_events(move || {
                        if is_exiting_touch() || closing() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .accessibility_elements_hidden(move || is_exiting_touch() || closing())
                    .role(move || {
                        if props.is_inline.get() {
                            props.role.get().unwrap_or(AccessibilityRole::Group)
                        } else {
                            AccessibilityRole::Group
                        }
                    })
                    .optional_label(move || {
                        if props.is_inline.get() {
                            let label = props.label.get().unwrap_or_else(|| {
                                header_name.get().unwrap_or_else(|| props.title.get())
                            });
                            (!label.is_empty()).then_some(label)
                        } else {
                            None
                        }
                    })
                    .accessibility_described_by(move || {
                        if props.is_inline.get() {
                            desc_target.map(|d| d.0)
                        } else {
                            None
                        }
                    })
                    .focusable(false)
                    .style_with(move |style| {
                        let fullscreen = props.variant.get() == DialogVariant::Fullscreen;
                        let mut style = if fullscreen {
                            let insets = safe_insets();
                            style
                                .w_full()
                                .h_full()
                                .rounded(theme::radius_none())
                                .pt(insets.top)
                                .pb(insets.bottom)
                                .pl(insets.left)
                                .pr(insets.right)
                        } else {
                            let base = style
                                .w(props.width.get().unwrap_or(px(400.).into()))
                                .max_w(relative(1.))
                                .max_h(props.max_height.get().unwrap_or(relative(0.75).into()))
                                .rounded(theme::radius_container());
                            ButtonElevation::High.style(base)
                        };
                        if !fullscreen && let Some(position) = props.position.get() {
                            style = style.absolute();
                            if let Some(value) = position.top {
                                style = style.top(value);
                            }
                            if let Some(value) = position.bottom {
                                style = style.bottom(value);
                            }
                            if let Some(value) = position.start {
                                style = if effective_rtl() {
                                    style.right(value)
                                } else {
                                    style.left(value)
                                };
                            }
                            if let Some(value) = position.end {
                                style = if effective_rtl() {
                                    style.left(value)
                                } else {
                                    style.right(value)
                                };
                            }
                        }
                        if !props.is_inline.get() {
                            let reduced = reduce_motion();
                            let visible = is_visible_phase();
                            if let Some(tm) = touch_motion {
                                let leaving = !tm.is_open.get();
                                if reduced {
                                    let fade = if desktop {
                                        style.transition_none()
                                    } else {
                                        theme::transition_opacity(style, theme::MotionSpec::REDUCED_FADE)
                                    };
                                    style = fade.opacity(if visible { 1.0 } else { 0.0 }).scale(1.0);
                                } else if leaving {
                                    style = theme::transition_opacity(style, theme::MotionSpec::EXIT)
                                        .opacity(0.0)
                                        .scale(1.0);
                                } else {
                                    let spec = theme::MotionSpec::new(
                                        theme::DURATION_MEDIUM_MAX,
                                        theme::EASE_ENTRANCE,
                                    );
                                    style = theme::transition_surface(style, spec)
                                        .opacity(if visible { 1.0 } else { 0.0 })
                                        .scale(if visible { 1.0 } else { 1.2 });
                                }
                            } else if reduced {
                                if desktop {
                                    style = style
                                        .transition_none()
                                        .opacity(1.0)
                                        .translate_x(px(0.0))
                                        .translate_y(px(0.0))
                                        .scale(1.0);
                                } else {
                                    style = theme::transition_opacity(
                                        style,
                                        theme::MotionSpec::REDUCED_FADE,
                                    )
                                    .opacity(if visible { 1.0 } else { 0.0 });
                                }
                            } else if fullscreen {
                                let spec = theme::MotionSpec::new(
                                    theme::DURATION_MEDIUM_MAX,
                                    theme::EASE_STANDARD,
                                );
                                style = theme::transition_opacity(style, spec)
                                    .opacity(if visible { 1.0 } else { 0.0 });
                            } else {
                                let (dx, dy) = if visible { (0.0, 0.0) } else { dir_offset.get() };
                                let spec = theme::MotionSpec::new(
                                    theme::DURATION_MEDIUM_MAX,
                                    theme::EASE_STANDARD,
                                );
                                style = theme::transition_surface(style, spec)
                                    .opacity(if visible { 1.0 } else { 0.0 })
                                    .translate_x(px(dx))
                                    .translate_y(px(dy))
                                    .scale(if visible { 1.0 } else { theme::LAYER_ENTER_SCALE });
                            }
                        }
                        style
                    })
                    .overflow_hidden()
                    .min_h(px(0.))
                    .gap(px(16.))
                    .bg(theme::surface)
                    .text_color(theme::foreground)
                    .child(when(
                        move || !props.title.get().is_empty(),
                        move || {
                            text(props.title)
                                .role(AccessibilityRole::Header)
                                .accessibility_level(2)
                                .flex_shrink_0()
                                .pt(move || block_padding(true))
                                .ps(move || inline_start.get())
                                .pe(move || inline_end.get())
                                .text_size(px(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                    ))
                    .child(
                        scroll()
                            .element_ref(&scroll_ref)
                            .min_h(px(0.))
                            .flex_shrink(1.0_f32)
                            .style_when(
                                move || props.variant.get() == DialogVariant::Fullscreen,
                                |s| s.flex_1(),
                            )
                            .child(
                                view()
                                    .element_ref(&content_ref)
                                    .on_layout(move |_: &Bounds<Points>| {
                                        layout_tick.update(|n| *n += 1);
                                    })
                                    .style_when(
                                        move || props.variant.get() == DialogVariant::Fullscreen,
                                        |s| s.h(relative(1.)).min_h(px(0.)).flex_shrink_0(),
                                    )
                                    .ps(move || container_padding.inline_start.get())
                                    .pe(move || container_padding.inline_end.get())
                                    .pt(move || container_padding.effective_block_start.get())
                                    .pb(move || container_padding.effective_block_end.get())
                                    .gap(px(16.))
                                    .child(dynamic(move || {
                                        props.children.get().render(cx.__host(), "dialog:children")
                                    })),
                            ),
                    )
            };
            dynamic(move || {
                if props.is_inline.get() {
                    return card().into_element();
                }

                nsh_base::dialog()
                    .role(move || {
                        props.role.get().unwrap_or_else(|| {
                            if props.purpose.get() == DialogPurpose::Required {
                                AccessibilityRole::AlertDialog
                            } else {
                                AccessibilityRole::Dialog
                            }
                        })
                    })
                    .animation(ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_backdrop_press(false)
                    .close_on_swipe(false)
                    .label(move || {
                        props.label.get().unwrap_or_else(|| {
                            header_name.get().unwrap_or_else(|| props.title.get())
                        })
                    })
                    .accessibility_described_by(move || desc_target.map(|d| d.0))
                    .pointer_events(move || {
                        if is_exiting_touch() || closing() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .accessibility_elements_hidden(move || is_exiting_touch() || closing())
                    .on_cancel(move || {
                        if props.purpose.get_untracked() != DialogPurpose::Required {
                            dismiss();
                        }
                    })
                    .flex_1()
                    .px(move || {
                        if props.variant.get() == DialogVariant::Fullscreen {
                            px(0.)
                        } else {
                            px(16.)
                        }
                    })
                    .items_center()
                    .justify_center()
                    .child(
                        interaction::non_button_pointer_activate(
                            view()
                                .absolute()
                                .inset_0()
                                .accessibility_elements_hidden(true)
                                .pointer_events(move || {
                                    if is_exiting_touch() || closing() {
                                        PointerEvents::None
                                    } else {
                                        PointerEvents::Auto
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
                                    theme::fade_enter_style(s, is_visible_phase())
                                }),
                            || false,
                            move |_: &PressEvent| {
                                if permits_backdrop(
                                    props.purpose.get_untracked(),
                                    props.dismiss_on_backdrop.get_untracked(),
                                ) {
                                    dismiss();
                                }
                            },
                        ),
                    )
                    .child(card())
                    .child(announcements.region())
                    .into_element()
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purpose_determines_backdrop_dismissal() {
        assert!(permits_backdrop(DialogPurpose::Info, None));
        assert!(!permits_backdrop(DialogPurpose::Info, Some(false)));
        assert!(!permits_backdrop(DialogPurpose::Form, Some(true)));
        assert!(!permits_backdrop(DialogPurpose::Required, Some(true)));
    }
}

#[derive(Clone, Copy)]
struct DialogContext {
    is_inline: Prop<bool>,
    name: Signal<Option<SharedString>>,
}

pub(super) fn inline_context() -> Option<Prop<bool>> {
    use_context::<DialogContext>().map(|dialog| dialog.is_inline)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PropEnum)]
pub enum DialogHeaderEdgeCompensation {
    Inline,
    Block,
    All,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    /// Main heading naming the dialog.
    pub title: Prop<Option<NodeContent>>,
    /// Supporting text below the title.
    pub subtitle: Prop<Option<NodeContent>>,
    /// Content before the title.
    pub start_content: Prop<Option<NodeContent>>,
    /// Actions after the title.
    pub end_content: Prop<Option<NodeContent>>,
    /// Axes on which trailing controls compensate for their own padding.
    pub end_content_edge_compensation: Prop<Option<DialogHeaderEdgeCompensation>>,
    /// Providing this callback adds the close action.
    pub on_open_change: Prop<Option<CallbackProp<bool>>>,
    /// Draw a separator below the header. Defaults to parent Layout's `defaultHasDividers`.
    pub has_divider: Prop<Option<bool>>,
}

fn is_renderable_header_slot(content: &NodeContent) -> bool {
    match content {
        NodeContent::Empty | NodeContent::Bool(_) => false,
        NodeContent::Text(value) => !value.is_empty(),
        _ => true,
    }
}

/// A heading and optional actions that name their parent Dialog.
#[component]
pub fn DialogHeader(props: DialogHeaderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<DialogContext>();
    let in_layout = super::layout::direct_layout_padding().is_some();
    let container_padding = super::scrollable_area::use_container_padding();
    let heading = element_ref();
    let sync_name = move || {
        if let Some(context) = context {
            spawn(async move {
                context.name.set(Some(heading.text_content().await.into()));
            });
        }
    };
    after_answer(move || {
        sync_name();
        if context.is_some_and(|context| !context.is_inline.get_untracked()) {
            heading.set_accessibility_focus();
        }
    });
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
                    "dialog-header:start_content",
                    |slot| slot.flex_shrink_0(),
                )
            }))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.))
                    .child(NodeContent::place(
                        props.title,
                        host,
                        "dialog-header:title",
                        move |slot| {
                            slot.element_ref(&heading)
                                .role(AccessibilityRole::Header)
                                .accessibility_level(2)
                                .on_layout(move |_: &Bounds<Points>| sync_name())
                                .text_size(px(20.))
                                .font_weight(FontWeight::SEMIBOLD)
                        },
                    ))
                    .child(when(has_subtitle, move || {
                        NodeContent::place(
                            props.subtitle,
                            host,
                            "dialog-header:subtitle",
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
                                "dialog-header:end_content",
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
        let header = crate::layout_header()
            .has_divider(props.has_divider)
            .padding_block_end(move || {
                (props.has_divider.get() == Some(false)).then_some(SpacingStep::from(0.))
            })
            .children(Some(NodeContent::new(row)));
        if let Some(cp) = container_padding {
            view()
                .style_with(move |style| {
                    let start = cp.inline_start.get();
                    let end = cp.inline_end.get();
                    let top = cp.effective_block_start.get();
                    let style = style.mt(px(-top.0));
                    if effective_rtl() {
                        style.mr(px(-start.0)).ml(px(-end.0))
                    } else {
                        style.ml(px(-start.0)).mr(px(-end.0))
                    }
                })
                .child(header)
                .into_element()
        } else {
            header.into_element()
        }
    }
}

impl DialogElement {
    /// Append native content, preserving earlier children and reactive inputs.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
    }
}
