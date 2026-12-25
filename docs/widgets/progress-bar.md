# Progress bars

People will wait patiently for almost anything, provided that they can see it
getting closer. A `ProgressBar` takes a fraction between 0 and 1, and fills that
much of itself.

<img alt="Bars at 25%, 60% and 80%, the last one thicker, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/progress-bar-light.png" width="300">
<img alt="Bars at 25%, 60% and 80%, the last one thicker, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/progress-bar-dark.png" width="300">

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
