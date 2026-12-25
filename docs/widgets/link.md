# `Link`

`Link` is a clickable line of text. `build` returns `true` in the frame it is
clicked. It does not open URLs.

<img alt="A link, normal, hovered and disabled, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/link-light.png" width="390">
<img alt="A link, normal, hovered and disabled, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/link-dark.png" width="390">

```rust
use blit_kit::{Flex, KitContext, Link};

fn footer<C: KitContext>(row: &mut Flex<'_, C>, show_notes: &mut bool) {
    if row.child().build(Link::new("Release notes")) {
        *show_notes = true;
    }
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the link is dim and never clicked |

The color is mixed from the theme's text and accent colors, then adjusted if
its contrast with the surface color is too low.
