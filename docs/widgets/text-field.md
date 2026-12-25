# Text fields

Up to now the program has done the talking. A `TextField` lets the user reply, on
one line or on several. It requires the `text-field` feature, which needs `std`.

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

The text, the cursor and the history of changes are kept in a `TextFieldState`,
which belongs to your program.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> The context must implement `blit_widget::Clipboard`, so that text can be
copied and pasted. If you use `Themed<DesktopContext<_>>`, this has been done for
you.

## Options

| Option | Default | Effect |
|---|---|---|
| `placeholder` | `""` | Shown in the weak color while the field is empty |
| `width` | `200.0` | Width of the field |
| `multiline` | `false` | Wraps the text, and Enter inserts a new line |
| `enabled` | `true` | When `false`, the text is dim and the field cannot be focused |

## More than one line

With `multiline(true)`, long lines are broken between words, and the field grows
to fit whatever is typed into it.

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

## What `build` returns

| Field | True when |
|---|---|
| `changed` | The text changed in this frame |
| `submitted` | Enter was pressed in this frame. Multi-line fields use Ctrl+Enter, or Cmd+Enter on macOS |
| `focused` | The field has the keyboard focus |

## The state

| Method | Does |
|---|---|
| `value()` | Returns the text |
| `set_value(text)` | Replaces the text and clears the undo history |
| `selected_text()` | Returns the selected part of the text |
| `max_undos(n)` | Builder method that limits the undo history |

## The keyboard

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

On a Macintosh, use Cmd for the shortcuts, and Option for moving or deleting by
word. Redo is Cmd+Shift+Z. Home and End are not bound.

## Exercises

**1.** **\[05\]** Why does a multi-line field not submit its text when Enter is pressed?

<details>
<summary>Answer</summary>

Because Enter is needed for starting a new line. A key can have only one meaning at a time, so submission is moved to Ctrl+Enter.

</details>

**2.** **\[15\]** A program calls `set_value` in every frame, to keep the field in agreement with a string stored elsewhere. The text looks fine. What has the user lost?

<details>
<summary>Answer</summary>

The ability to undo. Every call to `set_value` clears the history, since the old changes no longer apply to the new text. Call it only when the string has changed for some reason other than typing.

</details>
