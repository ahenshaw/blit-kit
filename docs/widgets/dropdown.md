# Dropdowns

A `Dropdown` offers a choice among many things in the space of one, at the price
of an extra click. It requires the `stateful` feature.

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

Two things are kept by your program. One is the index of the option selected,
which is what you care about. The other is a `DropdownState`, which is what the
dropdown cares about: whether its list is open, and how far the list has been
scrolled. Each dropdown needs a state of its own. When the selection changes,
`build` returns `true`.

## Options

| Option | Default | Effect |
|---|---|---|
| `width` | `160.0` | Width of the button and the list |
| `max_height` | `240.0` | Maximum height of the list before it scrolls |
| `enabled` | `true` | When `false`, the button is dim and the list is closed |

The list closes when an option is chosen, and also when the user clicks somewhere
else. It opens above the button if there is no room below. An option too long for
the button is cut off with an ellipsis, and an index that is out of range
leaves the button blank.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> Let `h` be the theme's control height. Each row of the list is `h − 2` units
tall, with a margin of 3 above and below, so a list of `n` options would like to
have the height `n(h − 2) + 6`. It is given the smallest of that number, its
`max_height`, and the height of the window; and if this is less than it would
like, it scrolls.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> To find out whether the list is open, call `DropdownState::is_open`.

## Exercises

**1.** **\[10\]** An impatient programmer writes `&mut DropdownState::default()` directly in the call, to avoid storing a state. What goes wrong?

<details>
<summary>Answer</summary>

The state is born anew in every frame, and is born closed. A click opens the list, the state is thrown away, and in the next frame the list is closed again. The user concludes that the dropdown is broken, and the user is right.

</details>

**2.** **\[M10\]** With the usual `h = 26` and `max_height = 240`, how many options fit before the list must scroll?

<details>
<summary>Answer</summary>

We need 24*n* + 6 ≤ 240, so *n* ≤ 9.75, and nine options fit.

</details>
