# blit-kit

Themed controls for [blit](https://github.com/nicoburniske/blit): buttons,
checkboxes, radios, switches, sliders, dropdowns, text fields and the like.

![The gallery example, in the dark theme](docs/gallery.png)

blit and `blit-widget` give the behaviour: layout, press and drag handling,
popovers, scrolling and text editing. They deliberately draw nothing of their
own. This crate gives them a look and turns them into controls, as
gpui-widgets does for gpui, using `blit-widget`'s pieces rather than redoing
them: the dropdown is its popover, the scroll panel is its scroll area, the
text field is `blit-gui-widget`'s text input.

## Use

Each widget is a blit `Widget`. Make one with its builder and build it into
a node with `Ui::build`, which returns what happened:

```rust
use blit_kit::{Button, ButtonVariant, Checkbox, Flex, KitContext, Slider, Theme};

/// A save button, a checkbox and a slider, in a row.
fn toolbar<C: KitContext>(row: &mut Flex<'_, C>, theme: &Theme, grid: &mut bool, zoom: &mut f32) {
    let save = Button::new(theme, "Save").variant(ButtonVariant::Primary);
    if row.child().build(save).clicked {
        // save
    }
    row.child().build(Checkbox::new(theme, grid, "Grid"));
    row.child().build(Slider::new(theme, zoom, 0.5, 4.0).step(0.25));
}
```

A `Theme` is plain data passed by reference. Start from `Theme::dark()`,
`Theme::light()` or `Theme::from_background(color)`, which works out every
other color from the window's, and change any field.

`KitContext` is what a blit context needs for the kit to draw in it:
rectangles, paths, text, and `blit-widget`'s tuning. Every `blit-desktop`
context has it.

```sh
cargo run --example gallery
```

shows every widget, in both themes.

## Two kinds of widget

- **Stateless** widgets take the value they show, such as a `&mut bool` or a
  `&mut f32`, and report what changed. What they need between frames, like a
  drag in progress, blit keeps for them.
- **Stateful** widgets have something of their own that outlives a frame:
  whether a dropdown is open, how far a panel is scrolled, a text field's
  cursor. That state is a value the app owns and passes in, as blit asks of
  anything lasting. The widget never hides it.

## Features and embedded targets

The crate is `no_std` with `alloc`, like blit, so it goes where blit goes.
Its core builds for `thumbv7em-none-eabihf` and `riscv32imac-unknown-none-elf`.

| Feature | Default | Adds | `no_std` |
|---|---|---|---|
| (none) | | the theme and the stateless widgets | yes |
| `stateful` | yes | `Dropdown`, `ScrollPanel` | yes |
| `text-field` | yes | `TextField` | no |

`text-field` needs `std` only because `blit-gui-widget`, whose text input it
wraps, does not declare `#![no_std]`, though everything it uses is `no_std`.
For an embedded target:

```toml
blit-kit = { version = "0.1", default-features = false, features = ["stateful"] }
```

## The widgets

Grouped into families as gpui-widgets groups them. Every family is
re-exported at the root, so `blit_kit::Button` and
`blit_kit::controls::button::Button` are the same.

| Family | Widgets |
|---|---|
| `display` | `Label` (with `heading` and `caption`), `Separator`, `ProgressBar` |
| `controls` | `Button` (default, primary, subtle; selected; disabled), `Link`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DragValue` |
| `containers` | `Panel`, `Collapsing`, `space`, `spring`, and with `stateful`, `ScrollPanel` |
| `selection` | with `stateful`: `Dropdown` |
| `input` | with `text-field`: `TextField`, one line or many |
| `theme` | `Theme`, `State`, and the `mix`, `shift` and `luminance` color helpers |

## Status

Not published. blit beyond its core is not on crates.io, so this takes it
from git, pinned to the commit `nodez-blit` uses.

## License

MIT or Apache-2.0, at your option.
