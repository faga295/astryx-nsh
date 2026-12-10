use astryx_nsh::{center, markdown};
use nsh_core::prelude::*;

const CONTENT: &str = "\
# Markdown Demo

Renders **markdown** with *design-system-consistent* styling.

## Features

- Headings mapped to the Astryx type scale
- **Bold**, *italic*, and ~~strikethrough~~ text
- [Links](https://example.com) with external detection

> Block quote indented text";

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(
        center()
            .width(DefiniteLength::from(px(400.0)))
            .max_width(DefiniteLength::from(relative(1.0)))
            .child(markdown(CONTENT)),
    )
}
