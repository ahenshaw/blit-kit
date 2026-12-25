# Using `DragValue`

`DragValue` edits an `f64` by dragging left and right. Unlike `Slider`, it works
without a minimum and maximum. `build` returns `true` in each frame the value
changes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/drag-value-dark.png">
  <img alt="A number field, normal, hovered, being dragged and disabled" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/drag-value-light.png" width="448">
</picture>

```rust
use blit_kit::{DragValue, Flex, KitContext};

fn stroke<C: KitContext>(row: &mut Flex<'_, C>, width: &mut f64) {
    let field = DragValue::new(width)
        .speed(0.1)
        .min(0.0)
        .max(100.0)
        .decimals(1)
        .suffix(" px");
    if row.child().build(field) {
        // Redraw with the new width.
    }
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `speed` | `1.0` | How much the value changes for each unit of pointer movement |
| `min`, `max` | no limit | Range the value is clamped to while dragging |
| `decimals` | `0` | Decimal places shown |
| `prefix`, `suffix` | `""` | Text around the number, such as a unit |
| `width` | `80.0` | Width of the field |
| `enabled` | `true` | When `false`, the number is dim and cannot be dragged |

## Notes

- The value depends on the distance from the start of the drag, so dragging past
  a limit and back to the start restores the original value.
- `decimals` only affects the displayed text. Round the value in your app if you
  need whole numbers.
- Typing a number is not supported.
