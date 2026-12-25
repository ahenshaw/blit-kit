# Using `Button`

`Button` is a push button with a text label. Building it returns blit's press
response; act when `clicked` is true.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-dark.png">
  <img alt="A primary Save button, a default Save as button and a subtle Cancel button" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-light.png" width="232">
</picture>

```rust
use blit_kit::{Button, ButtonVariant, Flex, KitContext};

fn actions<C: KitContext>(row: &mut Flex<'_, C>, unsaved: bool) {
    let save = Button::new("Save")
        .variant(ButtonVariant::Primary)
        .enabled(unsaved);
    if row.child().build(save).clicked {
        // Save the file.
    }
    if row.child().build(Button::new("Save as...")).clicked {
        // Ask for a name.
    }
    let cancel = Button::new("Cancel").variant(ButtonVariant::Subtle);
    if row.child().build(cancel).clicked {
        // Close the dialog.
    }
}
```

## Variants and states

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-dark.png">
  <img alt="Default, primary and subtle buttons, each normal, hovered, pressed, selected and disabled" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-light.png" width="520">
</picture>

| Variant | Use it for |
|---|---|
| `Default` | Most buttons |
| `Primary` | The one main action of a view |
| `Subtle` | Toolbars and lists, where a face on every button would be too much |

`selected` does not change how a `Primary` button looks.

## Options

| Option | Default | Effect |
|---|---|---|
| `variant` | `ButtonVariant::Default` | How much the button stands out |
| `enabled` | `true` | When `false`, the button is dim and never clicked |
| `selected` | `false` | Lights the button as if on, for the current tab or a toggle |
| `left_aligned` | `false` | Puts the label at the left instead of the middle |

## A column of buttons

In a column that stretches its children, `left_aligned` and `selected` make a
sidebar. A left-aligned label that does not fit is cut short with an ellipsis;
a centered one never is.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-left-aligned-dark.png">
  <img alt="A sidebar of left-aligned buttons with the first one selected" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-left-aligned-light.png" width="212">
</picture>

```rust
use blit_kit::{Button, ButtonVariant, Flex, KitContext};

fn sidebar<C: KitContext>(list: &mut Flex<'_, C>, folder: &mut usize) {
    for (index, name) in ["Inbox", "Drafts", "Archive"].into_iter().enumerate() {
        let button = Button::new(name)
            .variant(ButtonVariant::Subtle)
            .left_aligned(true)
            .selected(index == *folder);
        if list.child().build(button).clicked {
            *folder = index;
        }
    }
}
```

## Response

The response is `blit_widget::interact::press::Response`:

| Field | True when |
|---|---|
| `clicked` | The button was pressed and released over it, in this frame |
| `hovered` | The pointer is over it |
| `active` | It is being held down |
| `activated`, `deactivated` | A press began or ended in this frame |

It also has `contact`, the mouse or touch contact behind the press.
