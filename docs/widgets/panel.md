# Using `Panel`

`Panel` is a padded box with a column of widgets in it. Its `show` method takes a
closure that adds the widgets, and returns the closure's result.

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
| `fill` | the theme's `surface` | Background color |
| `outline` | `true` | Draws a border around the panel |
| `padding` | `8.0` | Space between the edge and the content |
| `gap` | the theme's `gap` | Space between the widgets in the column |

## Notes

- Children are stretched to the width of the panel.
- Text colors come from the theme and do not adapt to `fill`. If `fill` is very
  different from the theme's surface color, use `with_theme` to set a matching
  theme for the panel.
