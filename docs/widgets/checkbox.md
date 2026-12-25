# Checkboxes

A `Checkbox` shows the state of a `bool`, and flips it when clicked. The box is
small, but the target is not: the label can be clicked too.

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

The value belongs to your program. The checkbox borrows it with `&mut`, changes
it if need be, and gives it back. No second copy is kept inside the widget,
waiting to become stale.

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the checkbox is dim and cannot be toggled |

A [`Switch`](https://github.com/ahenshaw/blit-kit/blob/main/docs/widgets/switch.md)
does the same work with a different face. By custom a switch acts at once,
like the one on the wall, while a checkbox may wait politely for somebody to
press *Save*.

## Exercise

**\[10\]** In the example, suppose that both boxes are checked and the user turns the grid off. What becomes of `snap`?

<details>
<summary>Answer</summary>

It remains `true`, although its checkbox is now dim and cannot be changed. Snapping should therefore be done only when `*grid && *snap`. The advantage is that the user's preference is still there when the grid returns.

</details>
