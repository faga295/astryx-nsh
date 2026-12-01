use astryx_nsh::{CodeLanguageInput, NodeContent, button, code_block};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    let message = signal("Ready");
    let source = "@@ -41 +41 @@\n-let label = \"旧\";\n+let label = \"新\";\n";
    view()
        .gap(px(12.))
        .child(
            code_block(source)
                .language(CodeLanguageInput::from("rust"))
                .title("labels.rs")
                .is_diff(true)
                .has_line_numbers(true)
                .start_line_number(40.)
                .highlight_lines(vec![42.])
                .is_collapsible(true)
                .collapsible_threshold(3.)
                .end_content(NodeContent::element(
                    button("Review").on_click(move || message.set("Reviewed")),
                ))
                .on_copy(move || message.set("Source copied")),
        )
        .child(text(move || message.get()))
}
