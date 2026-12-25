# Using `Link`

`Link` is a line of text that can be clicked. Building it returns `true` in the
frame it is clicked. What a click does is up to you: it does not open anything
by itself.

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

## Notes

- The color is a mix of the theme's text and accent, adjusted where needed to
  stay readable on the theme's surface.
