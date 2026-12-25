use astryx_nsh::{CodeDiffSource, CodeDiffViewMode, CodeLanguageInput, code_diff};
use nsh_core::prelude::*;

const BEFORE: &str = "export function fetchUser(id: string) {\n  return fetch(`/api/users/${id}`).then((res) => res.json());\n}";
const AFTER: &str = "export async function fetchUser(id: string): Promise<User> {\n  const res = await fetch(`/api/users/${id}`);\n  if (!res.ok) throw new Error(`HTTP ${res.status}`);\n  return res.json();\n}";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        code_diff()
            .source(CodeDiffSource::Text {
                before: Some(BEFORE.into()),
                after: Some(AFTER.into()),
                path: Some("useUser.ts".into()),
                old_path: None,
                context_lines: None,
            })
            .language(Some(CodeLanguageInput::from("typescript")))
            .view_mode(CodeDiffViewMode::Split)
            .has_line_numbers(true)
            .collapsible(true),
    )
}
