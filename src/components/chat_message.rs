use super::chat::{ChatDensity, chat_children, slot, visible, words};
use crate::{NodeContent, icon, theme};
use nsh_core::{WebElement, element::StyleRefinement, prelude::*};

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
            match sender.get() {
                ChatMessageSender::Assistant => words("Message from assistant", "助手消息"),
                ChatMessageSender::User => words("Message from user", "用户消息"),
                ChatMessageSender::System => words("Message from system", "系统消息"),
            }
            .to_owned()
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
    let outside = move |v: View| {
        v.px(inset).style_with(move |s| {
            if user() {
                s.items_end()
            } else {
                s.items_start()
            }
        })
    };
    view()
        .text_color(theme::foreground)
        .max_w(move || {
            let measured = context.map(|c| c.column_width.get()).unwrap_or(px(0.));
            if props.width.get().is_some() || measured <= px(0.) {
                DefiniteLength::from(relative(1.))
            } else {
                DefiniteLength::from(px((measured.0 * 0.8).max(280.).min(measured.0)))
            }
        })
        .style_with(move |s| {
            if let Some(w) = props.width.get() {
                s.w(w)
            } else {
                s
            }
        })
        .child(NodeContent::place(props.name, host, "name", outside))
        .child(
            view()
                .min_w(px(0.))
                .px(inset)
                .py(move || {
                    if props.variant.get() == ChatMessageBubbleVariant::Ghost {
                        px(0.)
                    } else {
                        density().spacing(12., 12., 16.)
                    }
                })
                .style_with(move |mut s| {
                    s = s.rounded(density().spacing(8., 16., 16.));
                    if props.variant.get() == ChatMessageBubbleVariant::Filled {
                        s = s.bg(theme::neutral());
                    }
                    if let Some(group) = props.group.get() {
                        if group != ChatBubbleGroup::First {
                            s = if user() {
                                s.rounded_se(px(4.))
                            } else {
                                s.rounded_ss(px(4.))
                            };
                        }
                        if group != ChatBubbleGroup::Last {
                            s = if user() {
                                s.rounded_ee(px(4.))
                            } else {
                                s.rounded_es(px(4.))
                            };
                        }
                    }
                    s
                })
                .child(dynamic(move || {
                    props.children.get().render(host, "children")
                })),
        )
        .child(NodeContent::place(
            props.metadata,
            host,
            "metadata",
            outside,
        ))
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
                .text_size(px(12.))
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
                            .label(if nsh_core::element::locale().language() == "zh" {
                                format!("消息{label}")
                            } else {
                                format!("Message {}", label.to_lowercase())
                            })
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
    let divider = move || props.variant.get() == ChatSystemMessageVariant::Divider;
    let line = move || {
        when(divider, || {
            view()
                .flex_1()
                .h(px(1.))
                .bg(theme::border)
                .accessibility_elements_hidden(true)
        })
    };
    view()
        .w_full()
        .flex_row()
        .justify_center()
        .items_center()
        .gap(px(8.))
        .text_color(theme::secondary_foreground)
        .text_size(px(12.))
        .text_center()
        .py(move || if divider() { px(0.) } else { px(4.) })
        .child(line())
        .child(when(
            move || !divider(),
            move || slot(props.icon, host, "icon"),
        ))
        .child(dynamic(move || {
            props.children.get().render(host, "children")
        }))
        .child(line())
}
chat_children!(
    ChatMessageElement,
    ChatMessageBubbleElement,
    ChatSystemMessageElement
);
