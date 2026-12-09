use astryx_nsh::{ChatToolCallItem, ChatToolCallStatus, chat_tool_calls};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let mut read_file = ChatToolCallItem::new("read_file");
    read_file.status = ChatToolCallStatus::Complete;
    read_file.target = Some("Button.tsx".into());
    read_file.duration = Some("120ms".into());

    let mut run_tests = ChatToolCallItem::new("run_tests");
    run_tests.status = ChatToolCallStatus::Complete;
    run_tests.target = Some("yarn test".into());
    run_tests.duration = Some("1.2s".into());
    run_tests.additions = Some(12.0);
    run_tests.deletions = Some(3.0);

    view()
        .p(px(24.0))
        .child(chat_tool_calls(vec![read_file, run_tests]))
}
