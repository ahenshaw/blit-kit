# `ScrollPanel`

`ScrollPanel` scrolls its content vertically. It requires the `stateful` feature.
Your app stores a `ScrollState`, which records the scroll position.

<img alt="A list of tracks scrolled part of the way down, with a thin scrollbar, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/scroll-panel-light.png" width="272">
<img alt="A list of tracks scrolled part of the way down, with a thin scrollbar, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/scroll-panel-dark.png" width="272">

```rust
use blit_kit::blit::{Constraints, Size};
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::{Flex, KitContext, Label, ScrollPanel, ScrollState};

fn tracks<C: KitContext>(column: &mut Flex<'_, C>, scroll: &mut ScrollState, names: &[&str]) {
    let size = Size::new(240.0, 140.0);
    let view = column.child().constrain(Constraints { min: size, max: size });
    ScrollPanel::new(scroll).show(view, |ui| {
        let mut list = ui.layout(flex::column().gap(4.0).align(Align::Stretch));
        for name in names {
            list.child().build(Label::new(name));
        }
    });
}
```

## Options

| Option | Default | Effect |
|---|---|---|
| `speed` | `1.5` | Mouse wheel speed, as a multiple of blit's default |
| `bar` | `8.0` | Width of the scrollbar |

## Notes

- The panel only scrolls if its height is bounded. Give it a fixed size, as
  above, or use `.item(flex::item().grow())` to fill the rest of a column.
- The closure receives a plain `Ui`. Add a layout to it before adding widgets.
- The scrollbar is drawn over the content and hidden when everything fits.
- To scroll from code, call `scroll_to` on the state, or `jump_to` to skip the
  animation. Calling `jump_to` before the panel is first shown has no effect.
- The panel has no background.
