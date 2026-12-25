# Themes

Widgets read their colors and sizes from the `Theme` in the blit context.

<img alt="The same panel in the dark theme, the light theme, a theme from a navy background and a dark theme with a green accent" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/theme.png" width="424">

| Constructor | Result |
|---|---|
| `Theme::dark()` | Light text on dark gray. This is the default |
| `Theme::light()` | Dark text on light gray |
| `Theme::slate()` | Dark blue |
| `Theme::frost()` | Light blue-gray, the light counterpart of slate |
| `Theme::charcoal()` | Dark gray with a cyan accent |
| `Theme::paper()` | Warm light gray, the light counterpart of charcoal |
| `Theme::from_background(color)` | Other colors derived from the background color |

`with_accent(color)` changes the accent and primary colors, and sets the text
colors used on them to white or black. All fields are public and can be set directly.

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

## Slate, frost, charcoal and paper

<img alt="The same panel in the slate, frost, charcoal and paper themes" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/theme-elegance.png" width="424">

These use the colors and sizes of
[egui-elegance](https://github.com/matrix-research-inc/egui-elegance). Primary
buttons are blue, and other selected or focused controls use a sky or cyan
accent.

## Theme picker

`Theme::BUILT_IN` lists the name and constructor of each built-in theme.

```rust
use blit_kit::{Dropdown, DropdownState, Flex, KitContext, Theme};

fn picker<C: KitContext>(
    row: &mut Flex<'_, C>,
    list: &mut DropdownState,
    selected: &mut usize,
) -> Theme {
    let names = Theme::BUILT_IN.map(|(name, _)| name);
    row.child().build(Dropdown::new(list, &names, selected));
    let (_, theme) = Theme::BUILT_IN[*selected];
    theme()
}
```

Set the returned theme on the context at the start of the next frame.

## Changing the theme

Set the context's theme before building widgets. Your app draws the window's
background.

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

Use `with_theme` to change the theme for part of a window. It restores the
previous theme afterwards.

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
| `control`, `control_hover`, `control_active` | Control backgrounds when normal, hovered and pressed |
| `field` | Text fields, slider tracks, empty checkboxes |
| `text`, `text_weak` | Normal text, and dimmer text for hints, placeholders and disabled controls |
| `accent`, `on_accent` | Selected and focused controls, and the text and marks drawn on them |
| `primary`, `on_primary` | Primary buttons and their text |
| `warning`, `error` | Not used by any widget. Available for your app |

## Sizes

| Field | Default | Used for |
|---|---|---|
| `text_size`, `small_size`, `heading_size` | `14`, `12`, `18` | Text |
| `radius` | `3` | Corners of controls. Panels use twice this value |
| `border_width` | `1` | Outlines and separators |
| `control_height` | `26` | Buttons, fields and dropdowns |
| `padding_x`, `padding_y` | `10`, `4` | Horizontal and vertical padding inside controls |
| `gap` | `6` | Space between the parts of a widget |
