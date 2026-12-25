# blit-kit

Themed widgets for [blit](https://github.com/nicoburniske/blit): buttons,
checkboxes, radio buttons, switches, sliders, dropdowns, text fields and more.

![The gallery example, in the dark theme](https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/gallery.png)

`blit-widget` handles layout, input, popovers, scrolling and text editing, but
draws nothing. blit-kit adds the drawing and builds on those parts: the
dropdown uses `blit-widget`'s popover, the scroll panel its scroll area, and
the text field `blit-gui-widget`'s text input. The crate is laid out like
gpui-widgets.

## Usage

Each widget implements blit's `Widget`. Create it with its builder and pass
it to `Ui::build`, which returns its response:

```rust
use blit_kit::{Button, ButtonVariant, Checkbox, Flex, KitContext, Slider};

/// A save button, a checkbox and a slider, in a row.
fn toolbar<C: KitContext>(row: &mut Flex<'_, C>, grid: &mut bool, zoom: &mut f32) {
    let save = Button::new("Save").variant(ButtonVariant::Primary);
    if row.child().build(save).clicked {
        // save
    }
    row.child().build(Checkbox::new(grid, "Grid"));
    row.child().build(Slider::new(zoom, 0.5, 4.0).step(0.25));
}
```

Widgets read their colors and sizes from a `Theme` held by the blit context.
Wrap your context in `Themed` to give it one. With `blit-desktop`:

```rust
use blit_desktop::{DesktopContext, cpu};
use blit_kit::{Theme, Themed};

/// The `Context` type for your `blit_desktop::Application`.
type Context = Themed<DesktopContext<cpu::Backend>>;

fn context(graphics: cpu::Backend) -> Context {
    Themed::new(DesktopContext::new(graphics), Theme::dark())
}
```

The wrapped context is in the `context` field: `ui.context_mut().context.quit`,
for example.

`Theme` is a plain struct. Start from `Theme::dark()`, `Theme::light()` or
`Theme::from_background(color)`, which derives the other colors from the
background, then change any fields you like. To switch themes, set the
context's `theme` before building the widgets. To use another theme for part
of a window, build that part inside `with_theme`.

`Themed` works around any context that can draw rectangles, paths and text and
has `blit-widget`'s settings. You can also implement `KitContext` for a context
of your own instead.

To see every widget in both themes:

```sh
cargo run --example gallery
```

## Stateless and stateful widgets

- **Stateless** widgets take the value they edit, such as a `&mut bool` or
  `&mut f32`, and return whether it changed. blit stores any per-frame
  interaction state, such as an active drag.
- **Stateful** widgets need state that lasts between frames: whether a
  dropdown is open, a panel's scroll offset, a text field's cursor. The app
  owns that state and passes it in.

## Features and embedded targets

The crate is `no_std` with `alloc`, like blit. The core builds for
`thumbv7em-none-eabihf` and `riscv32imac-unknown-none-elf`.

| Feature | Default | Adds | `no_std` |
|---|---|---|---|
| (none) | | the theme and the stateless widgets | yes |
| `stateful` | yes | `Dropdown`, `ScrollPanel` | yes |
| `text-field` | yes | `TextField` | no |

`text-field` requires `std` because `blit-gui-widget` does not declare
`#![no_std]`, even though it uses only `core` and `alloc`. For an embedded
target:

```toml
blit-kit = { git = "https://github.com/ahenshaw/blit-kit", default-features = false, features = ["stateful"] }
```

## Widgets

The [widget guide](https://github.com/ahenshaw/blit-kit/blob/main/docs/widgets/README.md)
has a page for each widget, with pictures, examples and options.

Widgets are grouped into modules, and all are re-exported at the crate root:
`blit_kit::Button` is `blit_kit::controls::button::Button`.

| Module | Widgets |
|---|---|
| `display` | `Label` (with `heading` and `caption`), `Separator`, `ProgressBar` |
| `controls` | `Button` (default, primary, subtle; selected; disabled; left-aligned), `Link`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DragValue` |
| `containers` | `Panel`, `Collapsing`, `space`, `spring`, and `ScrollPanel` (`stateful`) |
| `selection` | `Dropdown` (`stateful`) |
| `input` | `TextField`, single- or multi-line (`text-field`) |
| `theme` | `Theme`, `Themed`, `with_theme`, `State`, and the color helpers `mix`, `shift` and `luminance` |

## Status

Not yet on crates.io. Most of blit is not on crates.io either, so blit-kit
depends on blit from git, pinned to a specific commit.

## License

MIT or Apache-2.0, at your option.
