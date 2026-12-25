# Buttons

We begin with the button, because everybody knows what one is for. You build
it, and in the same breath you ask whether it was clicked:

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

Notice that there is no separate place where clicks are "handled." The line that
draws the button is also the line that hears from it, so the two can never drift
apart.

## Three strengths, five states

<img alt="Default, primary and subtle buttons, each normal, hovered, pressed, selected and disabled, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-light.png" width="520">
<img alt="Default, primary and subtle buttons, each normal, hovered, pressed, selected and disabled, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/button-states-dark.png" width="520">

| Variant | Use it for |
|---|---|
| `Default` | Most buttons |
| `Primary` | The main action in a view |
| `Subtle` | Toolbars and lists |

If everything on a page is emphasized then nothing is, so a view ought to have
at most one `Primary` button. The figure rewards study: a selected `Primary`
button looks just like an ordinary one, since it was already wearing the accent
and has nothing brighter to put on.

## Options

| Option | Default | Effect |
|---|---|---|
| `variant` | `ButtonVariant::Default` | `Default`, `Primary` or `Subtle`, as above |
| `enabled` | `true` | When `false`, the button is dim and never clicked |
| `selected` | `false` | Tints the button with the accent, for the current tab or a toggle that is on |
| `left_aligned` | `false` | Aligns the label left. Labels are centered by default |

## Buttons in a column

Buttons center their labels, which is pleasant in a row and untidy in a column.
With `left_aligned` and `selected` you can make a respectable sidebar.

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

A left-aligned label that is too long is cut off with an ellipsis. A centered
label is never cut.

## What `build` returns

You will nearly always want `clicked`. The other fields of
`blit_widget::interact::press::Response` are there for special occasions.

| Field | True when |
|---|---|
| `clicked` | The button was clicked in this frame |
| `hovered` | The pointer is over the button |
| `active` | The button is being held down |
| `activated`, `deactivated` | A press began or ended in this frame |

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> There is one more field, called `contact`, which identifies the mouse or the
finger responsible for the press.
