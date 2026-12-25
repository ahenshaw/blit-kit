# Switches

A `Switch` is on or off, and shows which by the position of its knob. Like a
checkbox it borrows a `bool`, and `build` returns `true` in the frame when the
`bool` changes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/switch-dark.png">
  <img alt="A switch that is off, hovered, on, disabled and off, and disabled and on" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/switch-light.png" width="540">
</picture>

```rust
use blit_kit::{Flex, KitContext, Switch};

fn network<C: KitContext>(column: &mut Flex<'_, C>, wifi: &mut bool) {
    if column.child().build(Switch::new(wifi).text("Wi-Fi")) {
        // Turn the radio on or off.
    }
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `text` | none | Label beside the switch. Clicking it also toggles the switch |
| `enabled` | `true` | When `false`, the switch is dim and cannot be toggled |

Without `text` the switch stands alone, which is sometimes what you want at the
right-hand end of a row whose label is at the left.

## Exercise

**\[M10\]** The track of a switch is 2 units taller than the text, and 1.8 times as wide as it is tall. The knob is 4 units smaller than the track is tall, and keeps 2 units from the edge. How far does the knob travel, when the text size is 14?

<details>
<summary>Answer</summary>

The track is 16 tall and 28.8 wide, and the knob is 12 wide. The knob therefore travels 28.8 − 2 · 2 − 12 = 12.8 units, slightly more than its own width.

</details>
