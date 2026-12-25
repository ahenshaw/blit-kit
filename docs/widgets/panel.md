# Panels

A `Panel` is a padded box with a column inside. It says to the eye that certain
things belong together.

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

Since a panel has contents, it is given a closure that supplies them, by means
of a method called `show`. Whatever the closure returns, `show` returns too.

## Options

| Option | Default | Effect |
|---|---|---|
| `fill` | the theme's `surface` | Background color |
| `outline` | `true` | Draws a border around the panel |
| `padding` | `8.0` | Space between the edge and the content |
| `gap` | the theme's `gap` | Space between the widgets in the column |

Everything in the column is stretched to the width of the panel.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> A panel with a `fill` of its own does not change the colors of the things in
it. Pale text on a pale panel is elegant but illegible; when the `fill` is far
from the theme's surface color, use `with_theme` to give the panel a theme that
suits it.

## Exercise

**\[10\]** How would you put one panel inside another?

<details>
<summary>Answer</summary>

Call `Panel::new().show(outer.child(), ...)` within the closure of the first, where `outer` is that closure's argument. A panel needs only a child to live in, and does not ask whose child it is. (Two levels are usually plenty.)

</details>
