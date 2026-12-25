# Draggable numbers

Some numbers have no natural limits, such as the position of an object on a very
large drawing. A slider cannot help there. A `DragValue` shows the number itself,
and lets you pull it to the left or right.

<img alt="A number field, normal, hovered, being dragged and disabled, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/drag-value-light.png" width="448">
<img alt="A number field, normal, hovered, being dragged and disabled, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/drag-value-dark.png" width="448">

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

In each frame that the number changes, `build` returns `true`.

## Options

| Option | Default | Effect |
|---|---|---|
| `speed` | `1.0` | How much the value changes for each unit of pointer movement |
| `min`, `max` | no limit | Range the value is clamped to while dragging |
| `decimals` | `0` | Decimal places shown |
| `prefix`, `suffix` | `""` | Text around the number, such as a unit |
| `width` | `80.0` | Width of the field |
| `enabled` | `true` | When `false`, the number is dim and cannot be dragged |

## Going too far, and coming back

The obvious way to program such a widget is to add each small movement of the
pointer to the value, and to clamp as you go. The obvious way is slightly wrong.
What `DragValue` does is to remember the value at which the drag began, and the
total distance traveled since then. The new value is computed from those two
numbers, and so a pointer that returns to its starting point always restores the
starting value.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> Only the display is rounded to the given number of `decimals`. A slow drag
may leave 12.3 on the screen and 12.34 in memory. If your program needs whole
numbers, it should do the rounding.

One thing is missing: the number cannot be typed in.
