# Using `Label`

`Label` draws text in the theme's colors. It takes no input and returns
nothing.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/label-dark.png">
  <img alt="A heading, body text, a caption, a colored label, a label cut short and a wrapped label" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/label-light.png" width="260">
</picture>

```rust
use blit_kit::{Flex, KitContext, Label};

fn status<C: KitContext>(column: &mut Flex<'_, C>, free: &str) {
    let warning = column.context().theme().warning;
    column.child().build(Label::heading("Storage"));
    column.child().build(Label::new("Disk almost full").color(warning));
    column.child().build(Label::caption(free));
    column
        .child()
        .build(Label::new("Delete old recordings to make room.").wrap(true));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `size` | `TextSize::Body` | `Small`, `Body` or `Heading`, sized by the theme's `small_size`, `text_size` and `heading_size` |
| `weak` | `false` | Uses the theme's weak color, for hints |
| `color` | the theme's | A color of its own, which wins over `weak` |
| `wrap` | `false` | Wraps at word boundaries instead of cutting the text short |

`Label::heading(text)` is a label in the heading size. `Label::caption(text)`
is small and weak.

## Notes

- Without `wrap`, a label is one line, and ends in an ellipsis if there is not
  enough room for it.
- A wrapped label needs a limited width, such as a column that stretches its
  children or a `constrain` around the label.
