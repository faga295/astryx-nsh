use super::callback::CallbackProp;
use crate::{NodeContent, SpacingStep, theme};
use nsh_core::{
    element::{layout_rtl, watch_scroll},
    prelude::*,
};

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
    let inline_padding = move |start: bool| {
        let padding = props
            .padding
            .get()
            .unwrap_or(SpacingStep::from(4.))
            .points();
        let insets = safe_insets();
        let inset = if start != layout_rtl() {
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
        move || props.is_open.get().unwrap_or_else(|| props.open.get()),
        move || {
            let card = move || {
                view()
                    .on_press(|| {})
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
                    .focusable(false)
                    .style_with(move |style| {
                        let fullscreen = props.variant.get() == DialogVariant::Fullscreen;
                        let mut style = if fullscreen {
                            let insets = safe_insets();
                            style
                                .w_full()
                                .h_full()
                                .rounded(px(0.))
                                .pt(insets.top)
                                .pb(insets.bottom)
                                .pl(insets.left)
                                .pr(insets.right)
                        } else {
                            style
                                .w(props.width.get().unwrap_or(px(400.).into()))
                                .max_w(relative(1.))
                                .max_h(props.max_height.get().unwrap_or(relative(0.75).into()))
                                .rounded(px(12.))
                                .border(px(1.))
                                .border_color(theme::border())
                                .shadow_lg()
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
                                style = if layout_rtl() {
                                    style.right(value)
                                } else {
                                    style.left(value)
                                };
                            }
                            if let Some(value) = position.end {
                                style = if layout_rtl() {
                                    style.left(value)
                                } else {
                                    style.right(value)
                                };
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
                    .role(move || props.role.get().unwrap_or(AccessibilityRole::Dialog))
                    .animation(ModalAnimation::None)
                    .close_on_escape(false)
                    .close_on_backdrop_press(false)
                    .close_on_swipe(false)
                    .label(move || {
                        props.label.get().unwrap_or_else(|| {
                            header_name.get().unwrap_or_else(|| props.title.get())
                        })
                    })
                    .on_cancel(move || {
                        if props.purpose.get_untracked() != DialogPurpose::Required {
                            dismiss();
                        }
                    })
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .absolute()
                            .inset_0()
                            .accessibility_elements_hidden(true)
                            .bg(AdaptiveColor::rgb(0, 0).opacity(0.45))
                            .on_press(move || {
                                if permits_backdrop(
                                    props.purpose.get_untracked(),
                                    props.dismiss_on_backdrop.get_untracked(),
                                ) {
                                    dismiss();
                                }
                            })
                            .focusable(false),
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
    /// Draw a separator below the header.
    #[prop(default)]
    pub has_divider: Prop<bool>,
}

/// A heading and optional actions that name their parent Dialog.
#[component]
pub fn DialogHeader(props: DialogHeaderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<DialogContext>();
    let layout_pad = super::layout::direct_layout_padding();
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
    view()
        .flex_row()
        .items_start()
        .gap(px(12.))
        .flex_shrink_0()
        .style_with(move |mut style| {
            if let Some(pad) = layout_pad {
                let inset = pad.get();
                style = style.px(inset).pt(inset);
            }
            if props.has_divider.get() {
                style
                    .pb(px(16.))
                    .border_b(px(1.))
                    .border_color(theme::border)
            } else {
                style
            }
        })
        .child(NodeContent::place(
            props.start_content,
            cx.__host(),
            "dialog-header:start_content",
            |slot| slot.flex_shrink_0(),
        ))
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .child(NodeContent::place(
                    props.title,
                    cx.__host(),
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
                .child(NodeContent::place(
                    props.subtitle,
                    cx.__host(),
                    "dialog-header:subtitle",
                    |slot| {
                        slot.text_size(px(14.))
                            .text_color(theme::secondary_foreground)
                    },
                )),
        )
        .child(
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
                        style = if layout_rtl() {
                            style.ml(px(-8.))
                        } else {
                            style.mr(px(-8.))
                        };
                    }
                    if matches!(
                        compensation,
                        Some(
                            DialogHeaderEdgeCompensation::Block | DialogHeaderEdgeCompensation::All
                        )
                    ) {
                        style = style.my(px(-8.));
                    }
                    style
                })
                .child(NodeContent::place(
                    props.end_content,
                    cx.__host(),
                    "dialog-header:end_content",
                    |slot| slot,
                ))
                .child(when(
                    move || props.on_open_change.get().is_some(),
                    move || {
                        crate::button("Close dialog")
                            .is_icon_only(true)
                            .variant(crate::ButtonVariant::Ghost)
                            .icon(NodeContent::new(|| crate::icon("close")))
                            .on_click(move || {
                                if let Some(callback) = props.on_open_change.get_untracked() {
                                    spawn(async move {
                                        let _ = callback.call(false).await;
                                    });
                                }
                            })
                    },
                )),
        )
}

impl DialogElement {
    /// Append native content, preserving earlier children and reactive inputs.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        let previous = self.__element().__props_mut().children;
        let content = NodeContent::element(content);
        self.children(move || NodeContent::List(vec![previous.get(), content.clone()]))
    }
}
