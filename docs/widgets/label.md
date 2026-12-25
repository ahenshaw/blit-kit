# `Label`

`Label` draws text in the theme's colors.

<img alt="A heading, body text, a caption, a colored label, a label cut short and a wrapped label, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/label-light.png" width="260">
<img alt="A heading, body text, a caption, a colored label, a label cut short and a wrapped label, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/label-dark.png" width="260">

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
| `weak` | `false` | Uses the theme's weak color |
| `color` | the theme's | Text color. Overrides `weak` |
| `wrap` | `false` | Wraps at word boundaries. Without it, the label is a single line |

`Label::heading(text)` creates a label in the heading size.
`Label::caption(text)` creates a small label in the weak color.

Single-line labels are truncated with an ellipsis if they do not fit.

Wrapped labels need a bounded width. Put them in a column that stretches its
children, or set a width with `constrain`.
