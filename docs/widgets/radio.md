# Using `Radio`

`Radio` is one button in a group of choices. Create one per choice, all with the
same variable. A button is lit when the variable equals its value, and clicking
it sets the variable. `build` returns `true` in the frame the variable changes.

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
| `enabled` | `true` | When `false`, the button is dim and cannot be selected |

## Notes

- The value can be any type that implements `PartialEq`.
- Clicking the current choice returns `false`.
- If the variable equals none of the values, no button is lit.
- `Dropdown` takes less space when there are many choices.
