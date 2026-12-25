# Using `Checkbox`

`Checkbox` shows a `bool` and toggles it when the box or its label is clicked.
`build` returns `true` in the frame the value changes.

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
    // Snapping needs the grid.
    column
        .child()
        .build(Checkbox::new(snap, "Snap to grid").enabled(*grid));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the checkbox is dim and cannot be toggled |

## See also

`Switch` also edits a `bool`. It is usually used for settings that take effect
immediately.
