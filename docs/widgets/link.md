# Links

A `Link` is a button that has taken off its coat. Only the words remain, in a
color that suggests they can be clicked.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/link-dark.png">
  <img alt="A link, normal, hovered and disabled" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/link-light.png" width="390">
</picture>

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

The name should not raise false hopes. A `Link` tells you that it was clicked, by
returning `true` from `build`; it does not know how to open a web page, and your
program must do that.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> The color is six-tenths accent and four-tenths text. If that mixture is too
faint to read on the theme's surface color, it is moved toward the text color
until the contrast is at least 4.5.

## Exercise

**\[05\]** What color is a link while the pointer is over it?

<details>
<summary>Answer</summary>

The color of ordinary text. It is the change that catches the eye, more than the color changed to.

</details>
