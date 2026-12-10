use astryx_nsh::{CodeLanguageInput, code_block, syntax_theme};
use nsh_core::prelude::*;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        syntax_theme().theme("github-light").child(
            code_block("const status = response.ok ? 'success' : 'error';")
                .language(CodeLanguageInput::from("tsx"))
                .title(Some("status.ts".into())),
        ),
    )
}
