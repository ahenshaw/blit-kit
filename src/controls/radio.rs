//! One of a set of choices.

use blit::{Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, Justify, flex};

use crate::{KitContext, paint, theme};

/// A round button that shows whether `current` is `value`, and makes it so
/// when clicked. Give each choice its own `Radio` over the same `current`.
/// Returns whether it changed `current`.
#[doc = ""]
#[doc = include_str!("../../docs/widgets/radio.md")]
pub struct Radio<'a, T> {
    pub current: &'a mut T,
    pub value: T,
    pub text: &'a str,
    pub enabled: bool,
}

impl<'a, T> Radio<'a, T> {
    pub fn new(current: &'a mut T, value: T, text: &'a str) -> Self {
        Self {
            current,
            value,
            text,
            enabled: true,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl<C: KitContext, T: PartialEq> Widget<C> for Radio<'_, T> {
    type Response = bool;

    fn build(self, mut ui: Ui<'_, C>) -> bool {
        let theme = &theme::of(&ui);
        let press = if self.enabled {
            ui.interact(interact::press())
        } else {
            interact::press::Response::default()
        };
        let changed = press.clicked && *self.current != self.value;
        // Whether it is on once the click is applied: it was, or it just
        // became so.
        let on = changed || *self.current == self.value;
        if changed {
            *self.current = self.value;
        }
        let mut row = ui
            .layout(flex::row().gap(theme.gap).align(Align::Center))
            .pad(Sides::xy(0.0, theme.padding_y));
        let size = theme.text_size;
        let ring = if press.hovered && !on {
            theme.control_hover
        } else {
            theme.field
        };
        let accent = theme.accent_fill(self.enabled);
        let outline = if on { accent } else { theme.border };
        {
            let mut mark = row
                .child()
                .constrain(paint::exactly(size, size))
                .layout(flex::row().align(Align::Center).justify(Justify::Center));
            mark.insert(paint::frame(
                ring,
                outline,
                theme.border_width.max(1.0),
                size / 2.0,
            ));
            if on {
                let dot = size * 0.5;
                mark.child()
                    .constrain(paint::exactly(dot, dot))
                    .insert(paint::frame(accent, accent, 0.0, dot / 2.0));
            }
        }
        let text = if self.enabled {
            theme.text
        } else {
            theme.text_weak
        };
        paint::whole(&mut row, self.text, theme.text_size, text);
        changed
    }
}
