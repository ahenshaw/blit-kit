# Using `Radio`

`Radio` is one of a set of choices. Give each choice its own `Radio` over the
same variable: each shows whether the variable equals its value, and sets it
when clicked. Building one returns `true` in the frame it changes the variable.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/radio-dark.png">
  <img alt="Three radio buttons with the first one chosen, and the same three disabled" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/radio-light.png" width="290">
</picture>

```rust
use blit_kit::{Flex, KitContext, Radio};

#[derive(Clone, Copy, PartialEq)]
enum Alignment {
    Left,
    Center,
    Right,
}

fn alignment<C: KitContext>(row: &mut Flex<'_, C>, current: &mut Alignment) {
    for (value, name) in [
        (Alignment::Left, "Left"),
        (Alignment::Center, "Center"),
        (Alignment::Right, "Right"),
    ] {
        row.child().build(Radio::new(current, value, name));
    }
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the button is dim and cannot be chosen |

## Notes

- The value can be any type that implements `PartialEq`.
- Clicking the choice that is already set does nothing and returns `false`.
- If the variable equals none of the values, no button is lit.
- For a long list of choices, `Dropdown` takes less room.
