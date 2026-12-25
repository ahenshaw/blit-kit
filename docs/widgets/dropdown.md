# Using `Dropdown`

`Dropdown` picks one of a list of options. It needs the `stateful` feature.
Your app keeps two things: the index of the chosen option, and a
`DropdownState`, which holds whether the list is open and how far it is
scrolled. Building it returns `true` in the frame the choice changes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/dropdown-dark.png">
  <img alt="A closed dropdown, an open one with an option hovered, and a disabled one" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/dropdown-light.png" width="576">
</picture>

```rust
use blit_kit::{Dropdown, DropdownState, Flex, KitContext};

const MODES: [&str; 4] = ["Automatic", "Always", "Never", "Only when idle"];

#[derive(Default)]
struct Settings {
    mode: usize,
    mode_list: DropdownState,
}

fn mode<C: KitContext>(row: &mut Flex<'_, C>, settings: &mut Settings) {
    let dropdown = Dropdown::new(&mut settings.mode_list, &MODES, &mut settings.mode);
    if row.child().build(dropdown) {
        // `settings.mode` has just changed.
    }
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `width` | `160.0` | Width of the button and the list |
| `max_height` | `240.0` | Tallest the list gets before it scrolls |
| `enabled` | `true` | When `false`, the button is dim and the list is closed |

## Notes

- Give each dropdown its own `DropdownState`.
- Picking an option closes the list, and so does a click outside it. Picking
  the option already chosen returns `false`.
- The list opens with the chosen option in view. It opens above the button
  when there is no room below, and is never taller than the window.
- An option too long for the button is cut short with an ellipsis.
- If the index is past the end of the options, the button is blank.
- `DropdownState::is_open` tells whether the list is open.
