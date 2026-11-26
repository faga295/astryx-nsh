use std::time::Duration;

use astryx_nsh::{ChatToolCall, ChatToolCallStatus, button, chat_tool_calls, theme};
use nsh_core::{
    element::{desktop::window, input},
    prelude::*,
};

#[derive(Clone, Copy, Default, PartialEq)]
enum Reply {
    #[default]
    Idle,
    Pending,
    Running,
    Complete,
}

#[component]
pub fn Chat() -> impl IntoElement {
    window()
        .id("main")
        .title("Astryx Chat")
        .content(chat_screen)
}

fn chat_screen() -> impl IntoElement {
    use Reply::{Complete, Idle, Pending, Running};

    let chinese = signal(false);
    let words = move |en: &'static str, zh: &'static str| if chinese.get() { zh } else { en };
    let draft = signal(String::new());
    let sent = signal(String::new());
    let reply = signal(Idle);
    let working = computed(move || matches!(reply.get(), Pending | Running));

    let send = move || {
        let message = draft.with(|draft| draft.trim().to_owned());
        if message.is_empty() || working.get_untracked() {
            return;
        }
        sent.set(message);
        draft.set(String::new());
        reply.set(Pending);
        spawn(async move {
            timer(Duration::from_millis(400)).await;
            reply.set(Running);
            timer(Duration::from_millis(1000)).await;
            reply.set(Complete);
        });
    };

    scroll().flex_1().child(
        view()
            .p(px(16.))
            .gap(px(12.))
            .child(
                button(move || words("中文", "English"))
                    .variant(astryx_nsh::ButtonVariant::Ghost)
                    .on_click(move || chinese.update(|chinese| *chinese = !*chinese)),
            )
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        input()
                            .flex_1()
                            .min_w(px(0.))
                            .min_h(px(36.))
                            .px(px(8.))
                            .rounded(px(6.))
                            .border_1()
                            .border_color(theme::border)
                            .label(move || words("Message", "消息"))
                            .value(draft)
                            .on_change(move |value: &str| draft.set(value.to_owned()))
                            .on_submit(move |_: &str| send()),
                    )
                    .child(
                        button(move || words("Send", "发送"))
                            .variant(astryx_nsh::ButtonVariant::Primary)
                            .is_disabled(working)
                            .on_click(send),
                    ),
            )
            .child(when(
                move || reply.get() != Idle,
                move || {
                    view()
                        .min_w(px(0.))
                        .gap(px(8.))
                        .child(text(move || {
                            format!("{} {}", words("You:", "你："), sent.get())
                        }))
                        .child(text(move || {
                            if reply.get() == Complete {
                                words(
                                    "Assistant: README reviewed. Preview unavailable.",
                                    "助手：已检查 README，预览不可用。",
                                )
                            } else {
                                words("Assistant: Checking the project…", "助手：正在检查项目…")
                            }
                        }))
                        .child(
                            chat_tool_calls(move || tool_calls(reply.get(), chinese.get()))
                                .language(move || Some(words("en", "zh").into())),
                        )
                },
            )),
    )
}

fn tool_calls(reply: Reply, chinese: bool) -> Vec<ChatToolCall> {
    let words = |en, zh| if chinese { zh } else { en };
    let complete = reply == Reply::Complete;
    let mut read = ChatToolCall::new(words("Read file", "读取文件"));
    read.key = Some("read".into());
    read.target = Some("README.md".into());
    read.status = if reply == Reply::Pending {
        ChatToolCallStatus::Pending
    } else {
        ChatToolCallStatus::Complete
    };
    if reply != Reply::Pending {
        read.duration = Some("80 ms".into());
        read.result_detail = Some(
            words(
                "Found the local setup instructions.",
                "找到了本地安装说明。",
            )
            .into(),
        );
    }

    let mut preview = ChatToolCall::new(words("Load preview", "加载预览"));
    preview.key = Some("preview".into());
    preview.target = Some("docs/index.html".into());
    preview.status = match reply {
        Reply::Idle | Reply::Pending => ChatToolCallStatus::Pending,
        Reply::Running => ChatToolCallStatus::Running,
        Reply::Complete => ChatToolCallStatus::Error,
    };
    if complete {
        preview.error_message = Some(words("Preview unavailable", "预览不可用").into());
        preview.result_detail =
            Some(words("The preview server is offline.", "预览服务离线。").into());
    }
    vec![read, preview]
}

#[native_module("astryx-chat-example")]
fn native(registry: &mut Registry) {
    registry.register::<Chat>();
}
