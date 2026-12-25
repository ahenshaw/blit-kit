# Using `Separator`

`Separator` draws a thin horizontal or vertical line in the theme's border color.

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

## Notes

- Separators fill the space available along their length. Vertical ones are at
  least 1.3 times the theme's `text_size`.
- The thickness is the theme's `border_width`, with a minimum of 1.
