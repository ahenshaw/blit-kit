# Labels

A label puts words on the screen, and asks nothing in return. `Label` draws
them in the theme's colors, in one of three sizes.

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

If the words do not fit on the line, the label ends in an ellipsis... like
that. Say `wrap(true)` and it will break the line between words instead.

## Options

| Option | Default | Effect |
|---|---|---|
| `size` | `TextSize::Body` | `Small`, `Body` or `Heading`, sized by the theme's `small_size`, `text_size` and `heading_size` |
| `weak` | `false` | Uses the theme's weak color, for hints |
| `color` | the theme's | Text color. Overrides `weak` |
| `wrap` | `false` | Wraps at word boundaries. Without it, the label is a single line |

Two abbreviations are provided, since programmers are fond of them:
`Label::heading(text)` makes a large label, and `Label::caption(text)` makes a
small one in the weak color.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> A wrapped label must be told how wide it may be, for a line that is allowed
to go on forever has no reason to break. Put the label in a column that
stretches its children, or set the width with `constrain`.

## Exercise

**\[05\]** What is the color of `Label::caption("Hm").color(red)`?

<details>
<summary>Answer</summary>

Red. A `color` that you ask for by name takes precedence over `weak`, although the label is still small.

</details>
