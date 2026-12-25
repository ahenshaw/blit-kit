# Using `ScrollPanel`

`ScrollPanel` scrolls content that is taller than the room it has. It needs the
`stateful` feature. Your app keeps a `ScrollState`, which holds how far the
panel is scrolled.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/scroll-panel-dark.png">
  <img alt="A list of tracks scrolled part of the way down, with a thin scrollbar" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/scroll-panel-light.png" width="272">
</picture>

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
| `speed` | `1.5` | How far one notch of the wheel goes, against blit's default |
| `bar` | `8.0` | Width of the scrollbar |

## Notes

- Limit the panel's height, or it has no reason to scroll. Give it a fixed
  size, as above, or let it take the rest of a column with
  `.item(flex::item().grow())`.
- The closure is given a plain `Ui`, not a column, so lay the content out
  yourself.
- The scrollbar floats over the content, and disappears when everything fits.
- To scroll from code, call `scroll_to` on the state, or `jump_to` to skip the
  animation. A jump made before the panel is first shown has no effect.
- The panel draws no background. Put it in a `Panel` or draw one behind it.
