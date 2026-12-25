# Using `Checkbox`

`Checkbox` shows a `bool` and flips it when clicked. The label can be clicked
too. Building it returns `true` in the frame it flips.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/checkbox-dark.png">
  <img alt="A checkbox that is off, hovered, on, disabled and off, and disabled and on" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/checkbox-light.png" width="580">
</picture>

```rust
use blit_kit::{Checkbox, Flex, KitContext};

fn view_options<C: KitContext>(column: &mut Flex<'_, C>, grid: &mut bool, snap: &mut bool) {
    if column.child().build(Checkbox::new(grid, "Show grid")) {
        // `grid` has just changed.
    }
    // Only makes sense with a grid.
    column
        .child()
        .build(Checkbox::new(snap, "Snap to grid").enabled(*grid));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the checkbox is dim and cannot be flipped |

## See also

`Switch` does the same job with a different look. It suits settings that take
effect at once.
