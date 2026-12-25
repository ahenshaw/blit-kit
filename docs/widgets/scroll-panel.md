# Scrolling panels

When there is more to show than there is room to show it, we look at the
contents through a window. A `ScrollPanel` is such a window. It requires the
`stateful` feature.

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

The panel must remember how far it has been scrolled, and that memory is a
`ScrollState`, which your program keeps from one frame to the next.

## Options

| Option | Default | Effect |
|---|---|---|
| `speed` | `1.5` | Mouse wheel speed, as a multiple of blit's default |
| `bar` | `8.0` | Width of the scrollbar |

A few remarks may save you some puzzlement:

- The panel must be told how tall it may be. One that is allowed to be as tall
  as its contents will never have occasion to scroll. Give it a fixed size, as
  above, or use `.item(flex::item().grow())` to let it fill the rest of a column.
- The closure receives a plain `Ui`. Lay out a column in it before adding
  widgets.
- The scrollbar is drawn on top of the contents, and vanishes when everything
  fits.
- The panel has no background. Put it inside a `Panel` if you want one.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> To scroll by program, call `scroll_to` on the state, or `jump_to` if you would
rather arrive without the journey. A call to `jump_to` before the panel has first
been shown has no effect, because the panel does not yet know how tall its
contents are.

## Exercise

**\[10\]** What goes wrong if one `ScrollState` is shared by two panels?

<details>
<summary>Answer</summary>

Scrolling either one moves both. If their contents differ in height the two will also disagree about how far it is possible to go. Each panel deserves a state to itself.

</details>
