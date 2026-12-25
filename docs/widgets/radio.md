# Radio buttons

Car radios used to have a row of station buttons linked by a mechanism, so that
pushing one in made the others pop out. `Radio` has the same behavior, and the
mechanism is an ordinary variable.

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

Every button in the group borrows the same variable and has a value of its own.
A button is lit when the two are equal, and a click copies its value into the
variable. The buttons need not know about each other.

## Options

| Option | Default | Effect |
|---|---|---|
| `enabled` | `true` | When `false`, the button is dim and cannot be selected |

The value may be of any type that implements `PartialEq`. When a click changes
the variable, `build` returns `true`; a click on the button already lit changes
nothing, and returns `false`.

Three choices look well as radio buttons. Thirty do not, and should be put in a
[`Dropdown`](https://github.com/ahenshaw/blit-kit/blob/main/docs/widgets/dropdown.md).

## Exercises

**1.** **\[10\]** Three buttons set a tempo to 60, 120 or 180, but the tempo is now 90. Which button is lit?

<details>
<summary>Answer</summary>

None of them, since 90 equals none of the three values.

</details>

**2.** **\[15\]** Can the user ever get back to 90?

<details>
<summary>Answer</summary>

Not with these buttons. The way out of an unlisted value is a one-way street. If 90 matters, give it a button.

</details>
