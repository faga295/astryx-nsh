use astryx_nsh::{CodeLanguageInput, code_block};
use nsh_core::prelude::*;

const CODE: &str = "import {useState, useEffect} from 'react';\n\nexport function useUser(id: string) {\n  const [user, setUser] = useState<User | null>(null);\n\n  useEffect(() => {\n    fetch(`/api/users/${id}`)\n      .then(res => res.json())\n      .then(setUser);\n  }, [id]);\n\n  return user;\n}";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        code_block(CODE)
            .language(CodeLanguageInput::from("typescript"))
            .title("useUser.ts")
            .has_line_numbers(true)
            .has_copy_button(true),
    )
}
