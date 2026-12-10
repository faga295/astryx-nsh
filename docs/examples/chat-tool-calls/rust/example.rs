use astryx_nsh::{ChatToolCallItem, ChatToolCallStatus, chat_tool_calls};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mut bash = ChatToolCallItem::new("bash");
    bash.target = Some("git diff --stat".into());
    bash.status = ChatToolCallStatus::Complete;
    bash.duration = Some("340ms".into());

    let mut read = ChatToolCallItem::new("read");
    read.target = Some("src/utils/formatDate.ts".into());
    read.status = ChatToolCallStatus::Complete;
    read.duration = Some("45ms".into());

    let mut edit = ChatToolCallItem::new("edit");
    edit.target = Some("src/utils/formatDate.ts".into());
    edit.status = ChatToolCallStatus::Complete;
    edit.duration = Some("120ms".into());
    edit.additions = Some(12.0);
    edit.deletions = Some(3.0);

    view()
        .p(px(24.0))
        .child(chat_tool_calls(vec![bash, read, edit]).default_is_expanded(true))
}
