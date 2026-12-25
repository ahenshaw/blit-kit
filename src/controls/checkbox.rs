//! A box to tick.

use blit::{Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, Justify, flex};

use crate::{KitContext, paint, theme};

/// How big the box is, against the text size.
const BOX: f32 = 1.0;

blit::builder! {
    /// A box that shows `value` and flips it when clicked, with a label
    /// beside it that can be clicked too. Returns whether it flipped.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/checkbox.md")]
    pub struct Checkbox<'a> {
        new(value: &'a mut bool, text: &'a str),
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for Checkbox<'_> {
    type Response = bool;

    fn build(self, mut ui: Ui<'_, C>) -> bool {
        let theme = &theme::of(&ui);
        let press = if self.enabled {
            ui.interact(interact::press())
        } else {
            interact::press::Response::default()
        };
        if press.clicked {
            *self.value = !*self.value;
        }
        let on = *self.value;
        let mut row = ui
            .layout(flex::row().gap(theme.gap).align(Align::Center))
            .pad(Sides::xy(0.0, theme.padding_y));
        let size = theme.text_size * BOX;
        let fill = if on {
            theme.accent_fill(self.enabled)
        } else if press.hovered {
            theme.control_hover
        } else {
            theme.field
        };
        {
            let mut mark = row
                .child()
                .constrain(paint::exactly(size, size))
                .layout(flex::row().align(Align::Center).justify(Justify::Center));
            mark.insert(paint::frame(
                fill,
                theme.border,
                theme.border_width,
                theme.radius,
            ));
            if on {
                let face = theme.accent_mark(self.enabled);
                let width = (size / 8.0).max(1.5);
                mark.paint(move |cx, area| paint::tick(area, width, face, cx.context_mut()));
            }
        }
        let text = if self.enabled {
            theme.text
        } else {
            theme.text_weak
        };
        paint::whole(&mut row, self.text, theme.text_size, text);
        press.clicked
    }
}
