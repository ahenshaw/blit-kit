# Using `ProgressBar`

`ProgressBar` shows how far along something is. It takes no input and returns
nothing.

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
| `height` | `6.0` | Thickness of the bar; its ends are always round |

## Notes

- `fraction` runs from 0 to 1. Values outside that are clamped, and NaN, such
  as 0 / 0 in the example above, shows an empty bar.
