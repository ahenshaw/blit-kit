# Separators

A `Separator` is a line and nothing more. It is the simplest widget in this
collection, and it does its work best when nobody notices it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/separator-dark.png">
  <img alt="A vertical separator between toolbar buttons, and a horizontal one under them" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/separator-light.png" width="300">
</picture>

```rust
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::{Button, Flex, KitContext, Label, Separator};

fn editor<C: KitContext>(column: &mut Flex<'_, C>) {
    {
        let mut row = column
            .child()
            .layout(flex::row().gap(6.0).align(Align::Center));
        row.child().build(Button::new("Copy"));
        row.child().build(Separator::new().vertical(true));
        row.child().build(Button::new("Undo"));
    }
    column.child().build(Separator::new());
    column.child().build(Label::new("Below the line"));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `vertical` | `false` | Draws a vertical line |

A horizontal line is as wide as the space it is given, and a vertical one is as
tall. The thickness is the theme's `border_width`, but never less than 1.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> In a row whose height is not yet known, a vertical line has nothing to
stretch to. It then takes 1.3 times the theme's `text_size`, which looks right
between the buttons of a toolbar.

## Exercise

**\[05\]** How tall is that line in the standard theme, where the text size is 14?

<details>
<summary>Answer</summary>

It is 1.3 × 14 = 18.2 units tall, a little shorter than the buttons on either side of it, which are 26.

</details>
