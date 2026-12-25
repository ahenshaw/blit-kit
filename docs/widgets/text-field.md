# Using `TextField`

`TextField` edits text, on one line or several. It needs the `text-field`
feature, which requires `std`. Your app keeps a `TextFieldState`, which holds
the text, the cursor and the undo history.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-dark.png">
  <img alt="A text field that is empty, focused, with text selected, and disabled" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-light.png" width="464">
</picture>

```rust
use blit_kit::blit_widget::Clipboard;
use blit_kit::{Flex, KitContext, TextField, TextFieldState};

fn name<C: KitContext + Clipboard>(row: &mut Flex<'_, C>, name: &mut TextFieldState) {
    let response = row
        .child()
        .build(TextField::new(name).placeholder("Your name"));
    if response.submitted {
        // Enter was pressed: use `name.value()`.
    }
}
```

The context must also implement `blit_widget::Clipboard`, for copy and paste.
`Themed` does if the context it wraps does, as `blit-desktop`'s does.

## Options

| Option | Default | Effect |
|---|---|---|
| `placeholder` | `""` | Shown in the weak color while the field is empty |
| `width` | `200.0` | Width of the field |
| `multiline` | `false` | Wraps the text and takes Enter as a new line |
| `enabled` | `true` | When `false`, the text is dim and the field takes no focus |

## Several lines

A multi-line field grows taller with its text.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-multiline-dark.png">
  <img alt="A field with two lines of text, the second one wrapped" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-multiline-light.png" width="292">
</picture>

```rust
use blit_kit::blit_widget::Clipboard;
use blit_kit::{Flex, KitContext, TextField, TextFieldState};

fn notes<C: KitContext + Clipboard>(column: &mut Flex<'_, C>, notes: &mut TextFieldState) {
    let field = TextField::new(notes)
        .placeholder("Notes")
        .multiline(true)
        .width(260.0);
    if column.child().build(field).changed {
        // Mark the document as unsaved.
    }
}
```

## Response

| Field | True when |
|---|---|
| `changed` | The text changed in this frame |
| `submitted` | Enter was pressed in this frame; with `multiline`, Ctrl+Enter (Cmd+Enter on macOS) |
| `focused` | The field has the keyboard focus |

## State

| Method | Does |
|---|---|
| `value()` | Returns the text |
| `set_value(text)` | Replaces the text and clears the undo history |
| `selected_text()` | Returns the selected part of the text |
| `max_undos(n)` | Limits the undo history, when creating the state |

## Keys

| Keys | Action |
|---|---|
| Arrows, Home, End | Move the cursor; with Shift, select |
| Ctrl+Left, Ctrl+Right | Move by word |
| Ctrl+Backspace, Ctrl+Delete | Delete a word |
| Ctrl+A | Select all |
| Ctrl+C, Ctrl+X, Ctrl+V | Copy, cut, paste |
| Ctrl+Z | Undo |
| Ctrl+Y, Ctrl+Shift+Z | Redo |
| Escape | Leave the field |

On macOS the shortcuts use Cmd, the word keys use Option, redo is Cmd+Shift+Z
only, and Home and End do nothing.
