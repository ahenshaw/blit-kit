# blit-kit

Themed widgets for [blit](https://github.com/nicoburniske/blit): buttons,
checkboxes, radio buttons, switches, sliders, dropdowns, text fields and more.

![The gallery example, in the dark theme](https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/gallery.png)

![The gallery example, in the paper theme](https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/gallery-paper.png)

`blit-widget` provides unstyled layout, input, popovers, scrolling and text
editing. blit-kit adds styled widgets on top of it and `blit-gui-widget`. The
module layout follows gpui-widgets.

## Usage

Each widget implements blit's `Widget`. Create it with its builder and pass
it to `Ui::build`, which returns its response.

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
Wrap your context in `Themed` to add one. For example, with `blit-desktop`:

```rust
use blit_desktop::{DesktopContext, cpu};
use blit_kit::{Theme, Themed};

/// The `Context` type for your `blit_desktop::Application`.
type Context = Themed<DesktopContext<cpu::Backend>>;

fn context(graphics: cpu::Backend) -> Context {
    Themed::new(DesktopContext::new(graphics), Theme::dark())
}
```

The wrapped context is in the `context` field, so `quit` is at
`ui.context_mut().context.quit`.

`Theme` is a plain struct. Start from `Theme::dark()`, `Theme::light()`, one of
the egui-elegance themes (`slate`, `frost`, `charcoal` and `paper`), or
`Theme::from_background(color)`, which derives the other colors from the
background. All fields can be changed. To switch themes, set the
context's `theme` before building the widgets. To use another theme for part
of a window, build that part inside `with_theme`.

`Themed` can wrap any context that implements `Draw`. You can also implement
`KitContext` for your own context type.

To see the widgets in each built-in theme, run the gallery:

```sh
cargo run --example gallery
```

## Stateless and stateful widgets

Most widgets are stateless. Those that edit a value take a `&mut` reference to
it and return whether it changed.

`Dropdown`, `ScrollPanel` and `TextField` are stateful. Your app stores a state
object for each one and passes it in every frame. It holds things like the
scroll position or the text cursor.

## Features and embedded targets

The crate is `no_std` with `alloc`, like blit. The core builds for
`thumbv7em-none-eabihf` and `riscv32imac-unknown-none-elf`.

| Feature | Default | Adds | `no_std` |
|---|---|---|---|
| (none) | | the theme and the stateless widgets | yes |
| `stateful` | yes | `Dropdown`, `ScrollPanel` | yes |
| `text-field` | yes | `TextField` | no |

`text-field` requires `std` because the pinned version of `blit-gui-widget` does
not declare `#![no_std]`. Newer versions of blit do, so this will change when
blit-kit upgrades. For embedded targets, turn it off:

```toml
blit-kit = { git = "https://github.com/ahenshaw/blit-kit", default-features = false, features = ["stateful"] }
```

## Widgets

The [widget guide](https://github.com/ahenshaw/blit-kit/blob/main/docs/widgets/README.md)
has a page for each widget, with pictures, examples and options.

All widgets are re-exported at the crate root, so you can write
`blit_kit::Button` for `blit_kit::controls::button::Button`.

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
