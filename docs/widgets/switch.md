# Switches

A `Switch` is on or off, and shows which by the position of its knob. Like a
checkbox it borrows a `bool`, and `build` returns `true` in the frame when the
`bool` changes.

<img alt="A switch that is off, hovered, on, disabled and off, and disabled and on, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/switch-light.png" width="540">
<img alt="A switch that is off, hovered, on, disabled and off, and disabled and on, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/switch-dark.png" width="540">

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
