# Using `Panel`

`Panel` groups widgets in a padded box on the theme's surface color. Its
content goes in a column. `show` takes a closure that fills the column, and
returns what the closure returns.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/panel-dark.png">
  <img alt="A panel with a heading, a checkbox and a slider, beside one with its own fill and no outline" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/panel-light.png" width="440">
</picture>

```rust
use blit_kit::{Checkbox, Flex, KitContext, Label, Panel, Slider};

fn canvas<C: KitContext>(row: &mut Flex<'_, C>, grid: &mut bool, opacity: &mut f32) {
    Panel::new().show(row.child(), |panel| {
        panel.child().build(Label::heading("Canvas"));
        panel.child().build(Checkbox::new(grid, "Show grid"));
        panel.child().build(Slider::new(opacity, 0.0, 1.0));
    });
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `fill` | the theme's `surface` | A background color of its own |
| `outline` | `true` | Draws a border around the panel |
| `padding` | `8.0` | Space between the edge and the content |
| `gap` | the theme's `gap` | Space between the things in the column |

## Notes

- A panel is called with `show`, not passed to `build`, because it needs the
  closure.
- Children are stretched to the width of the panel.
- The theme's text colors are chosen for its own surface. With a `fill` far
  from that, build the panel inside `with_theme` too.
