# Sliders

A `Slider` is a picture of an interval, with a knob on it. That sounds simple
enough, but there is a small trap at each end of the track, and it is
instructive to see how they are avoided.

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

Press anywhere on the track and the knob goes there; keep holding, and the knob
follows. In each frame that the value changes, `build` returns `true`.

## Options

| Option | Default | Effect |
|---|---|---|
| `step` | `0.0` | Step size, counted from `min`. 0 disables stepping |
| `width` | `160.0` | Length of the track, excluding the displayed value |
| `show_value` | `true` | Shows the value after the track |
| `decimals` | `2` | Decimal places in the displayed value |
| `enabled` | `true` | When `false`, the filled part is gray and the knob does not move |

The option called `decimals` changes only what is displayed. To round the value,
use `step`.

## The ends of the track

If the center of the knob could go to the very end of the track, half the knob
would hang over the edge. Therefore the center keeps half a knob's width away
from each end.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> Let the track be `w` units wide with its left edge at `l`, let the knob be
`k` units wide, and let the pointer be at `x`. The slider computes

```text
t = (x − l − k/2) / (w − k),  clamped to 0 ≤ t ≤ 1
v = min + (max − min) t
```

The clamping lets a pointer that has wandered beyond the end of the track still
ask for the extreme value, which is what its owner surely had in mind.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> <img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> With a step `s > 0`, the value is then rounded to the nearest step,
counting from `min` and not from zero:

```text
v′ = min + s ⌊(v − min)/s + 1/2⌋
```

It is clamped to the range once more, because rounding can carry `v′` past
the end whenever `s` does not divide `max − min`.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> If your program supplies a value outside the range, the slider leaves it
alone until the user moves the knob. If the range itself is infinite or NaN, the
slider never changes the value at all. Numbers without natural limits are
better served by a
[`DragValue`](https://github.com/ahenshaw/blit-kit/blob/main/docs/widgets/drag-value.md).

## Exercises

**1.** **\[M10\]** The standard track is 160 units wide, and the standard knob is as wide as the text size, 14. If the slider runs from 0 to 10, how far must the pointer move to raise the value by 1?

<details>
<summary>Answer</summary>

The center travels 160 − 14 = 146 units while the value goes from 0 to 10, so the pointer must move 14.6 units.

</details>

**2.** **\[M20\]** A slider runs from 0 to 10 with a step of 4. Which values can the user reach by dragging?

<details>
<summary>Answer</summary>

The values 0, 4, 8 and 10. The formula gives 0 for *v* < 2, then 4 for 2 ≤ *v* < 6, and 8 for 6 ≤ *v* < 10. Only when *v* = 10 exactly does it give 12, which the final clamping reduces to 10. So the last value is obtained only at the very end of the track. Fortunately *t* is clamped too, and overshooting the end will do.

</details>

**3.** **\[15\]** What does `Slider::new(v, 1.0, 0.0)` do?

<details>
<summary>Answer</summary>

It runs backwards, with 1 at the left and 0 at the right. The formula for *v* does not care which limit is the larger.

</details>
