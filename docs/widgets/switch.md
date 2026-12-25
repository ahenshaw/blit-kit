# Using `Switch`

`Switch` shows a `bool` as an on/off switch and toggles it when clicked. `build`
returns `true` in the frame the value changes.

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
