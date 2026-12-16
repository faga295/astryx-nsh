use super::chat::{ChatDensity, chat_children, slot, visible, words};
use crate::{NodeContent, icon, theme};
use nsh_core::{LineHeight, WebElement, element::StyleRefinement, prelude::*};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PropEnum)]
pub enum ChatMessageSender {
    #[default]
    Assistant,
    User,
    System,
}

#[derive(Clone, Copy)]
pub(crate) struct ListDensity(pub Prop<ChatDensity>);

#[derive(Clone, Copy)]
struct MessageContext {
    sender: Prop<ChatMessageSender>,
    density: Memo<ChatDensity>,
    column_width: Signal<Points>,
    named_bubbles: Signal<u32>,
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatMessageProps {
    /// Assistant, user or system. Determines alignment and visible slots.
    pub sender: Prop<ChatMessageSender>,
    /// Avatar beside a user or assistant message.
    pub avatar: Prop<Option<NodeContent>>,
    /// Name placed before the content.
    pub name: Prop<Option<NodeContent>>,
    /// Content placed after the message or bubble.
    pub metadata: Prop<Option<NodeContent>>,
    /// Spacing scale for this component. The default is balanced.
    pub density: Prop<Option<ChatDensity>>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}

/// A message from a user, assistant or system, with sender-aware slots.
#[component]
pub fn ChatMessage(props: ChatMessageProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let message_ref = element_ref();
    super::chat_layout::track_message(host, message_ref);
    let parent = use_context::<ListDensity>();
    let sender = props.sender;
    let density = computed(move || {
        props
            .density
            .get()
            .or_else(|| parent.map(|p| p.0.get()))
            .unwrap_or_default()
    });
    let column_width = signal(px(0.));
    let named_bubbles = signal(0);
    provide_context(MessageContext {
        sender,
        density,
        column_width,
        named_bubbles,
    });
    let align = move |style: StyleRefinement| match sender.get() {
        ChatMessageSender::Assistant => style.items_start(),
        ChatMessageSender::User => style.items_end(),
        ChatMessageSender::System => style.items_center(),
    };
    let non_system = move || sender.get() != ChatMessageSender::System;
    let name_ref = element_ref();
    let measured = signal(String::new());
    let read_name = move || {
        spawn(async move {
            measured.set(name_ref.text_content().await);
        });
    };
    view()
        .element_ref(&message_ref)
        .web_element(WebElement::Article)
        .text_color(theme::foreground)
        .label(move || {
            if non_system()
                && let Some(name) = props.name.get().filter(visible)
            {
                let plain = name.plain_text();
                if !plain.is_empty() {
                    return plain;
                }
                let measured = measured.get();
                if !measured.is_empty() {
                    return measured;
                }
            }
            let sender_name = match sender.get() {
                ChatMessageSender::Assistant => "assistant",
                ChatMessageSender::User => "user",
                ChatMessageSender::System => "system",
            };
            super::i18n::translate_key_with(
                "@astryx.chatMessage.messageFrom",
                "Message from {sender}",
                "来自 {sender} 的消息",
                &[("sender", sender_name)],
            )
            .to_string()
        })
        .items_start()
        .min_w(px(0.))
        .style_with(move |s| match sender.get() {
            ChatMessageSender::User => s.flex_row_reverse(),
            ChatMessageSender::Assistant => s.flex_row(),
            ChatMessageSender::System => s.flex_row().justify_center(),
        })
        .gap(move || {
            if non_system() && props.avatar.get().as_ref().is_some_and(visible) {
                density.get().spacing(6., 8., 12.)
            } else {
                px(0.)
            }
        })
        .child(when(non_system, move || {
            NodeContent::place(props.avatar, host, "avatar", move |v| {
                v.flex_shrink_0().mt(move || {
                    if named_bubbles.get() > 0 {
                        px(20.)
                    } else {
                        px(0.)
                    }
                })
            })
        }))
        .child(
            view()
                .min_w(px(0.))
                .flex_1()
                .style_with(align)
                .max_w(move || relative(if non_system() { 1. } else { 0.9 }))
                .child(when(non_system, move || {
                    NodeContent::place(props.name, host, "name", move |v| {
                        v.element_ref(&name_ref)
                            .on_layout(move |_: &Bounds<Points>| read_name())
                            .mb(px(4.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(12.))
                            .line_height(LineHeight::Points(px(20.)))
                            .text_color(theme::secondary_foreground())
                    })
                }))
                .child(
                    view()
                        .w_full()
                        .on_layout(move |b: &Bounds<Points>| column_width.set(b.size.width))
                        .min_w(px(0.))
                        .style_with(align)
                        .gap(move || density.get().spacing(2., 4., 6.))
                        .child(dynamic(move || {
                            props.children.get().render(host, "children")
                        })),
                )
                .child(when(non_system, move || {
                    slot(props.metadata, host, "metadata")
                })),
        )
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PropEnum)]
pub enum ChatMessageBubbleVariant {
    #[default]
    Filled,
    Ghost,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, PropEnum)]
pub enum ChatBubbleGroup {
    First,
    Middle,
    Last,
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct ChatMessageBubbleProps {
    /// Visual treatment of the content.
    #[prop(default)]
    pub variant: Prop<ChatMessageBubbleVariant>,
    /// Name placed before the content.
    pub name: Prop<Option<NodeContent>>,
    /// Content placed after the message or bubble.
    pub metadata: Prop<Option<NodeContent>>,
    /// Position in a sequence of bubbles, used for logical corner radii.
    pub group: Prop<Option<ChatBubbleGroup>>,
    /// Explicit bubble width in points or as a percentage.
    pub width: Prop<Option<DefiniteLength>>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
/// Styled content within a message, with optional grouping and metadata.
#[component]
pub fn ChatMessageBubble(props: ChatMessageBubbleProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    let context = use_context::<MessageContext>();
    let density = move || context.map(|c| c.density.get()).unwrap_or_default();
    let user = move || context.is_some_and(|c| c.sender.get() == ChatMessageSender::User);
    if let Some(context) = context {
        effect(move || {
            if props.name.get().as_ref().is_some_and(visible) {
                context.named_bubbles.update(|n| *n += 1);
                cleanup(move || {
                    if let Some(n) = untracked(|| context.named_bubbles.try_get()) {
                        context.named_bubbles.try_set(n.saturating_sub(1));
                    }
                });
            }
        });
    }
    let inset = move || density().spacing(16., 16., 20.);
    let bubble_radius = move || {
        if density() == ChatDensity::Compact {
            theme::radius_container()
        } else {
            theme::radius_chat()
        }
    };
    let has_name = move || props.name.get().as_ref().is_some_and(visible);
    let has_metadata = move || props.metadata.get().as_ref().is_some_and(visible);
    let row_align = move |s: StyleRefinement| if user() { s.justify_end() } else { s.justify_start() };
    let bubble_width = move || -> DefiniteLength {
        if props.width.get().is_some() {
            return DefiniteLength::from(relative(1.));
        }
        let measured = context.map(|c| c.column_width.get()).unwrap_or(px(0.));
        if measured <= px(0.) {
            DefiniteLength::from(relative(1.))
        } else {
            DefiniteLength::from(px((measured.0 * 0.8).max(280.).min(measured.0)))
        }
    };
    let content = view()
        .min_w(px(0.))
        .style_with(move |s| {
            let s = s
                .rounded(bubble_radius())
                .text_size(px(14.))
                .line_height(LineHeight::Points(px(20.)));
            let s = if props.variant.get() == ChatMessageBubbleVariant::Filled {
                s.bg(theme::neutral())
            } else {
                s.bg(AdaptiveColor::TRANSPARENT)
            };
            let s = s.px(inset()).py(move || {
                if props.variant.get() == ChatMessageBubbleVariant::Ghost {
                    px(0.)
                } else {
                    density().spacing(12., 12., 16.)
                }
            });
            let s = s.style_with(move |mut s| {
                if let Some(group) = props.group.get() {
                    if group != ChatBubbleGroup::First {
                        s = if user() {
                            s.rounded_se(theme::radius_inner())
                        } else {
                            s.rounded_ss(theme::radius_inner())
                        };
                    }
                    if group != ChatBubbleGroup::Last {
                        s = if user() {
                            s.rounded_ee(theme::radius_inner())
                        } else {
                            s.rounded_es(theme::radius_inner())
                        };
                    }
                }
                s
            });
            let s = match props.width.get() {
                Some(w) => s.w(w),
                None => s.max_w(bubble_width()),
            };
            let _ = row_align;
            s
        })
        .child(dynamic(move || {
            props.children.get().render(host, "children")
        }));
    view()
        .w_full()
        .min_w(px(0.))
        .text_color(theme::foreground)
        .gap(px(0.))
        .child(when(has_name, move || {
            view()
                .w_full()
                .h(px(20.))
                .flex_row()
                .items_center()
                .px(inset())
                .mb(px(-6.))
                .style_with(row_align)
                .child(dynamic(move || {
                    props
                        .name
                        .get()
                        .filter(visible)
                        .map(|name| name.render(host, "name"))
                }))
        }))
        .child(
            view()
                .w_full()
                .min_w(px(0.))
                .flex_row()
                .style_with(row_align)
                .child(content),
        )
        .child(when(has_metadata, move || {
            view()
                .w_full()
                .flex_row()
                .px(inset())
                .mt(px(-6.))
                .style_with(row_align)
                .child(dynamic(move || {
                    props
                        .metadata
                        .get()
                        .filter(visible)
                        .map(|metadata| metadata.render(host, "metadata"))
                }))
        }))
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, PropEnum)]
pub enum ChatMessageStatus {
    Sending,
    Sent,
    Delivered,
    Read,
    Error,
}
impl ChatMessageStatus {
    fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Sending => ("clock", words("Sending", "发送中")),
            Self::Sent => ("check", words("Sent", "已发送")),
            Self::Delivered => ("checkDouble", words("Delivered", "已送达")),
            Self::Read => ("checkDouble", words("Read", "已读")),
            Self::Error => ("error", words("Failed", "发送失败")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatMessageMetadataProps {
    /// Timestamp displayed before the footer and delivery status.
    pub timestamp: Prop<Option<NodeContent>>,
    /// Additional content after the timestamp.
    pub footer: Prop<Option<NodeContent>>,
    /// Current status to display. Omit to hide the status.
    pub status: Prop<Option<ChatMessageStatus>>,
}
/// Timestamp, supplementary content and delivery status in reading order.
#[component]
pub fn ChatMessageMetadata(
    props: ChatMessageMetadataProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let host = cx.__host();
    let context = use_context::<MessageContext>();
    let timestamp = move || props.timestamp.get().as_ref().is_some_and(visible);
    let footer = move || props.footer.get().as_ref().is_some_and(visible);
    when(
        move || timestamp() || footer() || props.status.get().is_some(),
        move || {
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .text_size(px(12.))
                .line_height(LineHeight::Points(px(20.)))
                .text_color(theme::secondary_foreground)
                .style_with(move |s| {
                    if context.is_some_and(|c| c.sender.get() == ChatMessageSender::User) {
                        s.flex_row_reverse()
                    } else {
                        s
                    }
                })
                .child(slot(props.timestamp, host, "timestamp"))
                .child(when(
                    move || timestamp() && (footer() || props.status.get().is_some()),
                    || text("·"),
                ))
                .child(slot(props.footer, host, "footer"))
                .child(when(
                    move || footer() && props.status.get().is_some(),
                    || text("·"),
                ))
                .child(dynamic(move || {
                    props.status.get().map(|status| {
                        let (glyph, label) = status.description();
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(4.))
                            .label(super::i18n::translate_key_with(
                                "@astryx.chat.messageAriaLabel",
                                "Message {status}",
                                "消息{status}",
                                &[("status", &label.to_lowercase())],
                            ))
                            .style_with(move |s| {
                                if status == ChatMessageStatus::Sending && !reduce_motion() {
                                    s.animate_pulse()
                                } else {
                                    s
                                }
                            })
                            .text_color(if status == ChatMessageStatus::Error {
                                theme::danger()
                            } else {
                                theme::secondary_foreground()
                            })
                            .child(
                                icon(glyph)
                                    .size(crate::IconSize::Xsm)
                                    .color(crate::IconColor::Inherit),
                            )
                            .child(text(label))
                    })
                }))
        },
    )
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, PropEnum)]
pub enum ChatSystemMessageVariant {
    #[default]
    Default,
    Divider,
}
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatSystemMessageProps {
    /// Visual treatment of the content.
    #[prop(default)]
    pub variant: Prop<ChatSystemMessageVariant>,
    /// Leading icon in the default system message.
    pub icon: Prop<Option<NodeContent>>,
    /// Native content in reading order.
    pub children: Prop<NodeContent>,
}
/// A centered conversation event or a labeled divider.
#[component]
pub fn ChatSystemMessage(props: ChatSystemMessageProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let host = cx.__host();
    theme::enable_icon_foreground_inheritance();
    let divider = move || props.variant.get() == ChatSystemMessageVariant::Divider;
    dynamic(move || {
        if divider() {
            view()
                .w_full()
                .child(
                    crate::divider()
                        .label(Some(props.children.get().with_host(host)))
                        .into_element(),
                )
                .into_element()
        } else {
            view()
                .w_full()
                .flex_row()
                .justify_center()
                .items_center()
                .py(px(4.))
                .text_color(theme::secondary_foreground())
                .text_size(px(12.))
                .line_height(LineHeight::Points(px(20.)))
                .text_center()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.))
                        .child(when(
                            move || props.icon.get().as_ref().is_some_and(visible),
                            move || {
                                view()
                                    .flex_shrink_0()
                                    .items_center()
                                    .child(dynamic(move || {
                                        props
                                            .icon
                                            .get()
                                            .filter(visible)
                                            .map(|c| c.render(host, "icon"))
                                    }))
                            },
                        ))
                        .child(dynamic(move || {
                            props.children.get().render(host, "children")
                        })),
                )
                .into_element()
        }
    })
}
chat_children!(
    ChatMessageElement,
    ChatMessageBubbleElement,
    ChatSystemMessageElement
);
