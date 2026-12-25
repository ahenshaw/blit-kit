# `TextField`

`TextField` is a single-line or multi-line text input. It requires the
`text-field` feature, which needs `std`. Your app stores a `TextFieldState` with
the text, cursor position and undo history.

<img alt="A text field that is empty, focused, with text selected, and disabled, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-light.png" width="464">
<img alt="A text field that is empty, focused, with text selected, and disabled, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-dark.png" width="464">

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

The context must implement `blit_widget::Clipboard` for copy and paste.
`Themed<DesktopContext<_>>` already does.

## Options

| Option | Default | Effect |
|---|---|---|
| `placeholder` | `""` | Shown in the weak color while the field is empty |
| `width` | `200.0` | Width of the field |
| `multiline` | `false` | Wraps the text, and Enter inserts a new line |
| `enabled` | `true` | When `false`, the text is dim and the field cannot be focused |

## Multi-line fields

Multi-line fields grow to fit their text.

<img alt="A field with two lines of text, the second one wrapped, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-multiline-light.png" width="292">
<img alt="A field with two lines of text, the second one wrapped, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/text-field-multiline-dark.png" width="292">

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
| `submitted` | Enter was pressed in this frame. Multi-line fields use Ctrl+Enter, or Cmd+Enter on macOS |
| `focused` | The field has the keyboard focus |

## State

| Method | Does |
|---|---|
| `value()` | Returns the text |
| `set_value(text)` | Replaces the text and clears the undo history |
| `selected_text()` | Returns the selected part of the text |
| `max_undos(n)` | Builder method that limits the undo history |

## Keys

| Keys | Action |
|---|---|
| Arrows, Home, End | Move the cursor. Hold Shift to select |
| Ctrl+Left, Ctrl+Right | Move by word |
| Ctrl+Backspace, Ctrl+Delete | Delete a word |
| Ctrl+A | Select all |
| Ctrl+C, Ctrl+X, Ctrl+V | Copy, cut, paste |
| Ctrl+Z | Undo |
| Ctrl+Y, Ctrl+Shift+Z | Redo |
| Escape | Leave the field |

On macOS, use Cmd for shortcuts and Option for moving or deleting by word. Redo
is Cmd+Shift+Z. Home and End are not bound.
