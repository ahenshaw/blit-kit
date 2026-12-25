# `Slider`

`Slider` edits an `f32` between a minimum and a maximum. Press anywhere on the
track to move the knob there, or drag it. `build` returns `true` in each frame
the value changes.

<img alt="Sliders: the default, one with steps, one without its value shown and a disabled one, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/slider-light.png" width="330">
<img alt="Sliders: the default, one with steps, one without its value shown and a disabled one, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/slider-dark.png" width="330">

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
| `step` | `0.0` | Step size, counted from `min`. 0 disables stepping |
| `width` | `160.0` | Length of the track, excluding the displayed value |
| `show_value` | `true` | Shows the value after the track |
| `decimals` | `2` | Decimal places in the displayed value |
| `enabled` | `true` | When `false`, the filled part is gray and the knob does not move |

## Notes

- `decimals` only affects the displayed text. Use `step` to round the value.
- If `min` is greater than `max`, the slider runs from high to low.
- A value outside the range is unchanged until the user moves the slider. Until
  then the knob is drawn at the nearest end.
- If the range is infinite or NaN, the slider never changes the value.
- Use `DragValue` for numbers without a fixed range.
