use astryx_nsh::{CodeLanguageInput, code_block};
use nsh_core::prelude::*;

const CODE: &str = "import { Button } from \"astryx-nsh\";\n\nexport function App() {\n  return <Button label=\"Hello\" variant=\"primary\" />;\n}";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        code_block(CODE)
            .language(CodeLanguageInput::from("tsx"))
            .has_copy_button(true),
    )
}
