# `Dropdown`

`Dropdown` selects one option from a list. It requires the `stateful` feature.
Your app stores the index of the selected option and a `DropdownState`, which
records whether the list is open and its scroll position. `build` returns `true`
in the frame the selection changes.

<img alt="A closed dropdown, an open one with an option hovered, and a disabled one, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/dropdown-light.png" width="576">
<img alt="A closed dropdown, an open one with an option hovered, and a disabled one, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/dropdown-dark.png" width="576">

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
| `max_height` | `240.0` | Maximum height of the list before it scrolls |
| `enabled` | `true` | When `false`, the button is dim and the list is closed |

## Notes

- Give each dropdown its own `DropdownState`.
- Selecting an option or clicking outside the list closes it. Selecting the
  current option returns `false`.
- The list opens with the current option in view. It opens above the button if
  there is no room below, and its height is limited to the window's.
- Options too long for the button are truncated with an ellipsis.
- If the index is out of range, the button is blank.
- `DropdownState::is_open` returns whether the list is open.
