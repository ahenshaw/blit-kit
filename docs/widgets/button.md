# `Button`

`Button` is a push button with a text label. `build` returns blit's press
response, whose `clicked` field is true in the frame the button is clicked.

<img alt="A primary Save button, a default Save as button and a subtle Cancel button, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-light.png" width="232">
<img alt="A primary Save button, a default Save as button and a subtle Cancel button, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-dark.png" width="232">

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

<img alt="Default, primary and subtle buttons, each normal, hovered, pressed, selected and disabled, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-light.png" width="520">
<img alt="Default, primary and subtle buttons, each normal, hovered, pressed, selected and disabled, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-dark.png" width="520">

| Variant | Appearance |
|---|---|
| `Default` | Control color with an outline |
| `Primary` | Filled with the theme's `primary` color |
| `Subtle` | No background until hovered, pressed or selected |

`selected` does not change how a `Primary` button looks.

## Options

| Option | Default | Effect |
|---|---|---|
| `variant` | `ButtonVariant::Default` | `Default`, `Primary` or `Subtle`, as above |
| `enabled` | `true` | When `false`, the button is dim and never clicked |
| `selected` | `false` | Tints the button with the accent color |
| `left_aligned` | `false` | Aligns the label left. Labels are centered by default |

## A column of buttons

This sidebar uses `left_aligned` and `selected`. Left-aligned labels are truncated with an ellipsis if they do not
fit. Centered labels are never truncated.

<img alt="A sidebar of left-aligned buttons with the first one selected, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-left-aligned-light.png" width="212">
<img alt="A sidebar of left-aligned buttons with the first one selected, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-left-aligned-dark.png" width="212">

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

`build` returns a `blit_widget::interact::press::Response`.

| Field | True when |
|---|---|
| `clicked` | The button was clicked in this frame |
| `hovered` | The pointer is over the button |
| `active` | The button is being held down |
| `activated`, `deactivated` | A press began or ended in this frame |

The `contact` field identifies the mouse or touch contact that made the press.
