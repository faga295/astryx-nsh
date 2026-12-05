use astryx_nsh::{
    ButtonVariant, CodeLanguageInput, SyntaxThemeDefinition, button, code_block, dracula,
    github_light, one_dark_pro, syntax_theme,
};
use nsh_core::prelude::*;

const SNIPPET: &str = "pub fn greet(name: &str) -> String {\n    let count = 3;\n    format!(\"Hello, {name}! ({count})\")\n}\n";

pub fn scene() -> impl IntoElement {
    let active = signal(one_dark_pro());

    view()
        .gap(px(16.))
        .child(
            view()
                .flex_row()
                .gap(px(8.))
                .child(preset_button("One Dark Pro", one_dark_pro, active))
                .child(preset_button("Dracula", dracula, active))
                .child(preset_button("GitHub Light", github_light, active)),
        )
        .child(
            syntax_theme().theme(move || active.get()).child(
                view()
                    .gap(px(12.))
                    .child(text(move || format!("Theme: {}", active.get().name)))
                    .child(
                        code_block(SNIPPET)
                            .language(CodeLanguageInput::from("rust"))
                            .title("greet.rs")
                            .has_line_numbers(true),
                    ),
            ),
        )
}

fn preset_button(
    label: &'static str,
    make_theme: fn() -> SyntaxThemeDefinition,
    active: Signal<SyntaxThemeDefinition>,
) -> impl IntoElement {
    let preset_name = make_theme().name;
    button(label)
        .variant(move || {
            if active.get().name == preset_name {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            }
        })
        .on_click(move || active.set(make_theme()))
}
