use super::chat::{ChatDensity, chat_children, slot, words};
use super::chat_composer_input::chat_composer_input;
use crate::{ButtonSize, ButtonVariant, CallbackProp, NodeContent, button, icon, theme};
use nsh_core::{LiveRegion, prelude::*};

pub type ChatComposerDensity = ChatDensity;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatComposerElevation {
    None,
    #[default]
    Low,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
pub enum ChatComposerStatusType {
    Error,
    Warning,
}
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ChatComposerStatus {
    pub r#type: ChatComposerStatusType,
    pub message: Option<SharedString>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatStatusPosition {
    Top,
    #[default]
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerProps {
    /// Receive the trimmed message before the composer clears the draft.
    #[prop(rename = "onSubmit")]
    pub submit_handler: Prop<crate::ChatRequiredHandler<SharedString>>,
    /// Serialized draft. Omit to use the local draft or the surrounding composer.
    pub value: Prop<Option<SharedString>>,
    /// Hint displayed while the input is empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Prevent edits and sending. The stop action is still available.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Replace Send with Stop while a response is in progress.
    #[prop(default)]
    pub is_stop_shown: Prop<bool>,
    /// Spacing scale for this component. The default is balanced.
    #[prop(default)]
    pub density: Prop<ChatDensity>,
    /// Resting shadow for the composer surface. Defaults to low.
    #[prop(default)]
    pub elevation: Prop<ChatComposerElevation>,
    /// Content above the editor, usually a ChatComposerDrawer.
    pub drawer: Prop<Option<NodeContent>>,
    /// Controls on the leading side of the header.
    pub header_actions: Prop<Option<NodeContent>>,
    /// Context on the trailing side of the header.
    pub header_context: Prop<Option<NodeContent>>,
    /// Custom editor. Defaults to ChatComposerInput.
    pub input: Prop<Option<NodeContent>>,
    /// Actions at the start of the footer.
    pub footer_actions: Prop<Option<NodeContent>>,
    /// Additional controls immediately before Send.
    pub send_actions: Prop<Option<NodeContent>>,
    /// Replacement for the built-in ChatSendButton.
    pub send_button: Prop<Option<NodeContent>>,
    /// Current status to display. Omit to hide the status.
    pub status: Prop<Option<ChatComposerStatus>>,
    /// Where to place the composer status. Defaults to bottom.
    #[prop(default)]
    pub status_position: Prop<ChatStatusPosition>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatComposerEvent {
    /// The requested draft value.
    #[args(event)]
    Change(SharedString),
    /// Interrupt the current response.
    Stop,
}

#[derive(Clone, Copy)]
pub(crate) struct ComposerContext {
    pub value: Memo<SharedString>,
    internal: Signal<SharedString>,
    controlled: Prop<Option<SharedString>>,
    submit_handler: Prop<crate::ChatRequiredHandler<SharedString>>,
    pub disabled: Prop<bool>,
    pub stop_shown: Prop<bool>,
    pub placeholder: Prop<Option<SharedString>>,
    pub editor: ElementRef,
    cx: Scope<ChatComposerEvent>,
}
impl ComposerContext {
    pub(crate) fn change(self, value: SharedString) {
        if self.controlled.get_untracked().is_none() {
            self.internal.set(value.clone());
        }
        self.cx.emit(ChatComposerEvent::Change(value));
    }
    pub(crate) fn submit(self, value: &str) {
        let message = value.trim();
        if self.disabled.get_untracked() || message.is_empty() {
            return;
        }
        self.submit_handler
            .get_untracked()
            .call(message.to_owned().into(), move || self.change("".into()));
    }
}

/// Compose, submit and interrupt messages with a controlled or local draft.
#[component]
pub fn ChatComposer(props: ChatComposerProps, cx: Scope<ChatComposerEvent>) -> impl IntoElement {
    let host = cx.__host();
    let internal = signal(SharedString::default());
    let ctx = ComposerContext {
        value: computed(move || props.value.get().unwrap_or_else(|| internal.get())),
        internal,
        controlled: props.value,
        submit_handler: props.submit_handler,
        disabled: props.is_disabled,
        stop_shown: props.is_stop_shown,
        placeholder: props.placeholder,
        editor: element_ref(),
        cx,
    };
    provide_context(ctx);
    let status_bar = move |position| {
        dynamic(move || {
            props
                .status
                .get()
                .filter(|_| props.status_position.get() == position)
                .map(|status| {
                    let error = status.r#type == ChatComposerStatusType::Error;
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(8.))
                        .p(px(8.))
                        .bg(if error {
                            theme::danger_muted()
                        } else {
                            theme::adaptive(
                                "astryx-warning-muted",
                                AdaptiveColor::rgb(0xfae19e, 0xe2b623),
                            )
                        })
                        .text_color(if error {
                            theme::on_danger_muted()
                        } else {
                            theme::adaptive(
                                "astryx-on-warning-muted",
                                AdaptiveColor::rgb(0x4b3900, 0xeec448),
                            )
                        })
                        .accessibility_live_region(move || {
                            if error {
                                LiveRegion::Assertive
                            } else {
                                LiveRegion::Polite
                            }
                        })
                        .child(icon(if error { "error" } else { "warning" }))
                        .child(text(status.message.unwrap_or_default()))
                })
        })
    };
    let focus_editor = move || {
        if !props.is_disabled.get_untracked() {
            if let Some(focus) = props.input.get_untracked().and_then(|c| c.focus_callback()) {
                spawn(async move {
                    let _ = focus.call(()).await;
                });
            } else {
                ctx.editor.focus();
                let end = ctx.value.get_untracked().encode_utf16().count() as u32;
                ctx.editor.set_selection(end, end);
            }
        }
    };
    view()
        .min_w(px(0.))
        .child(status_bar(ChatStatusPosition::Top))
        .child(slot(props.drawer, host, "drawer"))
        .child(
            view()
                .min_w(px(0.))
                .p(move || props.density.get().spacing(8., 12., 12.))
                .gap(px(8.))
                .rounded(px(12.))
                .border_1()
                .border_color(theme::border)
                .bg(theme::surface)
                .style_with(move |s| {
                    if props.elevation.get() == ChatComposerElevation::Low {
                        s.shadow_sm()
                    } else {
                        s
                    }
                })
                .focus_within(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(focus_editor)
                .child(when(
                    move || {
                        props.header_context.get().is_some() || props.header_actions.get().is_some()
                    },
                    move || {
                        view()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .gap(px(8.))
                            .child(slot(props.header_actions, host, "headerActions"))
                            .child(slot(props.header_context, host, "headerContext"))
                    },
                ))
                .child(dynamic(move || {
                    props.input.get().map_or_else(
                        || chat_composer_input().into_element(),
                        |c| c.render(host, "input"),
                    )
                }))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(8.))
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .flex_1()
                                .min_w(px(0.))
                                .child(slot(props.footer_actions, host, "footerActions")),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(4.))
                                .child(slot(props.send_actions, host, "sendActions"))
                                .child(dynamic(move || {
                                    props.send_button.get().map_or_else(
                                        || chat_send_button().into_element(),
                                        |c| c.render(host, "sendButton"),
                                    )
                                })),
                        ),
                ),
        )
        .child(status_bar(ChatStatusPosition::Bottom))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ChatSendButtonSize {
    Sm,
    #[default]
    Md,
}
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatSendButtonProps {
    /// Replace Send with Stop while a response is in progress.
    pub is_stop_shown: Prop<Option<bool>>,
    /// Prevent edits and sending. The stop action is still available.
    pub is_disabled: Prop<Option<bool>>,
    /// Run when Send is activated. Overrides the composer handler.
    pub on_send: Prop<Option<CallbackProp>>,
    /// Run when Stop is activated. Overrides the composer handler.
    pub on_stop: Prop<Option<CallbackProp>>,
    /// Custom Send icon.
    pub send_icon: Prop<Option<NodeContent>>,
    /// Custom Stop icon.
    pub stop_icon: Prop<Option<NodeContent>>,
    /// Button height, sm or md. Defaults to md.
    #[prop(default)]
    pub size: Prop<ChatSendButtonSize>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatSendButtonEvent {
    /// The button was activated.
    Click,
}
/// Send or stop a response, using the surrounding composer unless overridden.
#[component]
pub fn ChatSendButton(
    props: ChatSendButtonProps,
    cx: Scope<ChatSendButtonEvent>,
) -> impl IntoElement {
    let ctx = use_context::<ComposerContext>();
    let stop = move || {
        props
            .is_stop_shown
            .get()
            .unwrap_or_else(|| ctx.is_some_and(|c| c.stop_shown.get()))
    };
    button(move || {
        if stop() {
            words("Stop", "停止")
        } else {
            words("Send", "发送")
        }
    })
    .variant(move || {
        if stop() {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        }
    })
    .size(move || {
        if props.size.get() == ChatSendButtonSize::Sm {
            ButtonSize::Sm
        } else {
            ButtonSize::Md
        }
    })
    .is_icon_only(true)
    .icon(move || {
        Some(if stop() {
            props
                .stop_icon
                .get()
                .unwrap_or_else(|| NodeContent::new(|| icon("stop")))
        } else {
            props
                .send_icon
                .get()
                .unwrap_or_else(|| NodeContent::new(|| icon("arrowUp")))
        })
    })
    .is_disabled(move || {
        !stop()
            && props.is_disabled.get().unwrap_or_else(|| {
                ctx.is_none_or(|c| c.disabled.get() || c.value.get().trim().is_empty())
            })
    })
    .on_click(move || {
        let stop = stop();
        let callback = if stop {
            props.on_stop.get_untracked()
        } else {
            props.on_send.get_untracked()
        };
        if let Some(callback) = callback {
            spawn(async move {
                let _ = callback.call(()).await;
                cx.emit(ChatSendButtonEvent::Click);
            });
        } else {
            if let Some(ctx) = ctx {
                if stop {
                    ctx.cx.emit(ChatComposerEvent::Stop);
                } else {
                    ctx.submit(&ctx.value.get_untracked());
                }
            }
            cx.emit(ChatSendButtonEvent::Click);
        }
    })
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatComposerDrawerProps {
    /// Item count. Supplying a count enables the drawer disclosure.
    pub count: Prop<Option<u32>>,
    /// Accessible name or visible label of the control.
    pub label: Prop<Option<SharedString>>,
    /// Content displayed by the collapsed toggle in place of the count and label.
    pub collapsed_summary: Prop<Option<NodeContent>>,
    /// Controlled disclosure state.
    pub is_collapsed: Prop<Option<bool>>,
    /// Initial state when isCollapsed is absent. Defaults to expanded.
    #[prop(default)]
    pub default_is_collapsed: Prop<bool>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
#[derive(Clone, Debug, PartialEq, Event)]
pub enum ChatComposerDrawerEvent {
    /// The requested drawer disclosure state.
    #[args(event)]
    CollapsedChange(bool),
}
/// Attachment or context drawer with an optional disclosure.
#[component]
pub fn ChatComposerDrawer(
    props: ChatComposerDrawerProps,
    cx: Scope<ChatComposerDrawerEvent>,
) -> impl IntoElement {
    let internal = signal(props.default_is_collapsed.get_untracked());
    let collapsed = move || {
        props.count.get().is_some() && props.is_collapsed.get().unwrap_or_else(|| internal.get())
    };
    let label = move || {
        props
            .label
            .get()
            .unwrap_or_else(|| words("Items", "项目").into())
    };
    let region = element_ref();
    view()
        .rounded(px(8.))
        .bg(theme::neutral)
        .child(when(
            move || props.count.get().is_some(),
            move || {
                view()
                    .focusable(true)
                    .role(AccessibilityRole::Button)
                    .cursor_pointer()
                    .min_h(px(28.))
                    .items_center()
                    .justify_center()
                    .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                    .accessibility_controls(move || Some(region))
                    .accessibility_state(move || AccessibilityState {
                        expanded: Some(!collapsed()),
                        ..Default::default()
                    })
                    .label(move || {
                        format!(
                            "{} {}",
                            if collapsed() {
                                words("Expand", "展开")
                            } else {
                                words("Collapse", "收起")
                            },
                            label()
                        )
                    })
                    .on_press(move || {
                        let next = !collapsed();
                        if props.is_collapsed.get_untracked().is_none() {
                            internal.set(next);
                        }
                        cx.emit(ChatComposerDrawerEvent::CollapsedChange(next));
                    })
                    .child(dynamic(move || {
                        if collapsed() {
                            props.collapsed_summary.get().map_or_else(
                                || {
                                    text(format!(
                                        "{} {}",
                                        props.count.get().unwrap_or_default(),
                                        label()
                                    ))
                                    .into_element()
                                },
                                |c| c.render(cx.__host(), "collapsedSummary"),
                            )
                        } else {
                            view()
                                .w(px(28.))
                                .h(px(4.))
                                .rounded_full()
                                .bg(theme::border)
                                .into_element()
                        }
                    }))
            },
        ))
        .child(
            view()
                .element_ref(&region)
                .style_with(move |s| if collapsed() { s.hidden() } else { s.p(px(8.)) })
                .accessibility_elements_hidden(collapsed)
                .child(dynamic(move || {
                    props.children.get().render(cx.__host(), "children")
                })),
        )
}
chat_children!(ChatComposerDrawerElement);

impl ChatComposerElement {
    /// Set the handler for a successfully submitted draft.
    pub fn on_submit(self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.submit_handler(crate::ChatRequiredHandler::new(move |value| {
            handler(&value)
        }))
    }
}
