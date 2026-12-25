# Using `Slider`

`Slider` sets an `f32` between two limits. Pressing the track moves the knob
there, and dragging carries it along. Building it returns `true` in each frame
the value changes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/slider-dark.png">
  <img alt="Sliders: the default, one with steps, one without its value shown and a disabled one" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/slider-light.png" width="330">
</picture>

```rust
use blit_kit::{Flex, KitContext, Slider};

fn rating<C: KitContext>(column: &mut Flex<'_, C>, volume: &mut f32, stars: &mut f32) {
    if column.child().build(Slider::new(volume, 0.0, 1.0)) {
        // Set the volume.
    }
    column
        .child()
        .build(Slider::new(stars, 0.0, 10.0).step(1.0).decimals(0));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `step` | `0.0` | Values snap to steps of this size counted from `min`; 0 means no steps |
| `width` | `160.0` | Length of the track, without the value shown after it |
| `show_value` | `true` | Shows the value after the track |
| `decimals` | `2` | Digits after the point in the value shown |
| `enabled` | `true` | When `false`, the filled part is gray and the knob does not move |

## Notes

- `decimals` only affects the text. Use `step` to round the value itself.
- `min` may be greater than `max`, which puts the larger number at the left.
- A value outside the range is left alone until the slider is used; the knob
  sits at the nearest end.
- If the range is infinite or NaN, the slider never changes the value.
- For numbers with no natural limits, use `DragValue`.
