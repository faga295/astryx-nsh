use astryx_nsh::markdown;
use nsh_core::prelude::*;

const CONTENT: &str = r#"## Getting Started

Install the package:

```bash
npm install @astryxdesign/core
```

Then import and use any component:

```tsx
import {Button} from '@astryxdesign/core/Button';
```

**Bold**, *italic*, and `inline code` all work."#;

pub fn scene() -> impl IntoElement {
    view().p(px(24.0)).child(markdown(CONTENT))
}
