# Using themes

Widgets take their colors and sizes from the `Theme` in the blit context.

<img alt="The same panel in the dark theme, the light theme, a theme from a navy background and a dark theme with a green accent" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/theme.png" width="424">

| Start from | Gives |
|---|---|
| `Theme::dark()` | Light text on dark gray; the default |
| `Theme::light()` | Dark text on light gray |
| `Theme::from_background(color)` | Text, surfaces and controls worked out from the background |

`with_accent(color)` changes the accent of any theme, and picks white or black
for the text on it. Every field is public, so anything else can be set
directly:

```rust
use blit_kit::Theme;
use blit_kit::blit_gui::color::Color;

fn roomy() -> Theme {
    let mut theme = Theme::from_background(Color::rgb(0x14, 0x1E, 0x33))
        .with_accent(Color::rgb(0x3E, 0x9B, 0x5F));
    theme.radius = 6.0;
    theme.control_height = 32.0;
    theme
}
```

## Changing the theme

Set the context's theme before building the widgets that should use it. The
theme does not draw the window's background, so do that yourself:

```rust
use blit_kit::blit::Ui;
use blit_kit::blit_gui::rectangle::Rectangle;
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::{KitContext, Label, Theme};

fn window<C: KitContext>(mut ui: Ui<'_, C>, dark: bool) {
    let theme = if dark { Theme::dark() } else { Theme::light() };
    *ui.context_mut().theme_mut() = theme;
    let mut root = ui.layout(flex::column().gap(12.0).align(Align::Stretch));
    root.insert(Rectangle::new().background(theme.background));
    root.child().build(Label::new("Hello"));
}
```

For part of a window, `with_theme` puts the outer theme back afterwards:

```rust
use blit_kit::{Button, ButtonVariant, Flex, KitContext, with_theme};

fn delete<C: KitContext>(row: &mut Flex<'_, C>) {
    let theme = *row.context().theme();
    with_theme(row, theme.with_accent(theme.error), |row| {
        let delete = Button::new("Delete").variant(ButtonVariant::Primary);
        if row.child().build(delete).clicked {
            // Delete it.
        }
    });
}
```

## Colors

| Field | Used for |
|---|---|
| `background` | The window |
| `surface` | Panels and popups |
| `border` | Outlines and separators |
| `control`, `control_hover`, `control_active` | A control's face: normal, under the pointer, pressed |
| `field` | Text fields, slider tracks, empty checkboxes |
| `text`, `text_weak` | Text; hints, placeholders and disabled controls |
| `accent`, `on_accent` | What is on, chosen or focused; text and marks on it |
| `warning`, `error` | For your own use; no widget uses them |

## Sizes

| Field | Default | Used for |
|---|---|---|
| `text_size`, `small_size`, `heading_size` | `14`, `12`, `18` | Text |
| `radius` | `3` | Corners of controls; panels use twice this |
| `border_width` | `1` | Outlines and separators |
| `control_height` | `26` | Buttons, fields and dropdowns |
| `padding_x`, `padding_y` | `10`, `4` | Space between a control's edge and its label |
| `gap` | `6` | Space between the parts of a widget |
