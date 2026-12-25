# Progress bars

People will wait patiently for almost anything, provided that they can see it
getting closer. A `ProgressBar` takes a fraction between 0 and 1, and fills that
much of itself.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/progress-bar-dark.png">
  <img alt="Bars at 25%, 60% and 80%, the last one thicker" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/progress-bar-light.png" width="300">
</picture>

```rust
use blit_kit::{Flex, KitContext, ProgressBar};

fn download<C: KitContext>(column: &mut Flex<'_, C>, done: u64, total: u64) {
    let fraction = done as f32 / total as f32;
    column.child().build(ProgressBar::new(fraction).width(220.0));
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `width` | `160.0` | Length of the bar |
| `height` | `6.0` | Thickness of the bar |

Fractions less than 0 are treated as 0, and fractions greater than 1 are treated
as 1. If the fraction is not a number at all, the bar is empty.

## Exercise

**\[M15\]** What does the example above display when `total` is 0?

<details>
<summary>Answer</summary>

If `done` is also 0, the quotient 0/0 is NaN and the bar is empty. If `done` is positive, the quotient is infinite, which is clamped to 1, and the bar is full. Both are reasonable replies to an unreasonable question.

</details>
