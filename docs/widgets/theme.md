# Themes

Every widget consults the `Theme` in the blit context for its colors and sizes.
If you dislike the way something looks, this is the page you want.

<img alt="The same panel in the dark theme, the light theme, a theme from a navy background and a dark theme with a green accent" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/theme.png" width="424">

| Constructor | Result |
|---|---|
| `Theme::dark()` | Light text on dark gray. This is the default |
| `Theme::light()` | Dark text on light gray |
| `Theme::from_background(color)` | Other colors derived from the background color |

You can say `with_accent(color)` to change the accent of any theme; the text
drawn on the accent becomes white or black, whichever suits it. And if you want
to adjust something else, by all means do so, for every field is public.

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

Set the theme before building the widgets that are to use it. The background of
the window is your program's responsibility, and the theme merely suggests a
color for it.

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

To use a different theme in one corner of the window, call `with_theme`. It puts
the old theme back when it has finished, as a considerate guest replaces the
books on the shelf.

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

## How readable is a color?

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> A program cannot know whether a color is readable, but it can measure
*contrast*. Let `L` be the amount of light a color gives off, where black is 0 and
white is 1. The W3C's guidelines for web pages define the contrast of two colors,
the first one lighter, as

```text
C = (L₁ + 0.05) / (L₂ + 0.05)
```

They ask for `C ≥ 4.5` in ordinary text. When `from_background` finds that a color
has too little contrast, it moves the color toward that of the text until there is
enough.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> <img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> To find `L`, each channel must be converted from the sRGB scale, which was
designed for eyes, to one that is proportional to light. The official conversion
involves the power 2.4. But blit-kit also runs on small machines with no
operating system, where Rust's `core` library offers no power function; so for a
channel `c` between 0 and 1 it uses

```text
c (c (0.305306 c + 0.6821711) + 0.0125229)
```

which needs only multiplication and addition.

## Exercises

**1.** **\[M10\]** What is the greatest possible contrast?

<details>
<summary>Answer</summary>

Black against white gives 1.05/0.05 = 21.

</details>

**2.** **\[M15\]** Check that the polynomial does the right thing at *c* = 0 and *c* = 1.

<details>
<summary>Answer</summary>

At 0 it vanishes, because of the factor *c* in front. At 1 it is the sum of the coefficients, 0.305306 + 0.6821711 + 0.0125229 = 1, exactly.

</details>
