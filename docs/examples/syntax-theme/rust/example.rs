use astryx_nsh::{
    CodeLanguageInput, StackDirection, TextColor, TextType, TextWeight, code_block, one_dark_pro,
    stack, syntax_theme,
};
use nsh_core::prelude::*;

const SAMPLE_CODE: &str = "async function save() {\n  await api.update(values);\n  toast.show('Saved');\n}";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        syntax_theme().theme(one_dark_pro()).child(
            stack()
                .direction(StackDirection::Vertical)
                .gap(2.0)
                .width(DefiniteLength::from(px(360.0)))
                .max_width(DefiniteLength::from(relative(1.0)))
                .child(
                    astryx_nsh::text("One Dark Pro preset")
                        .text_type(TextType::Supporting)
                        .weight(Some(TextWeight::Bold))
                        .color(Some(TextColor::Secondary)),
                )
                .child(code_block(SAMPLE_CODE).language(CodeLanguageInput::from("tsx"))),
        ),
    )
}
