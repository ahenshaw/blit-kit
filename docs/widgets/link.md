# Using `Link`

`Link` is a clickable line of text. `build` returns `true` in the frame it is
clicked. Your app handles the click, including opening a URL if you want one.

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

- The color is mixed from the theme's text and accent colors, then adjusted if
  its contrast with the surface color is too low.
