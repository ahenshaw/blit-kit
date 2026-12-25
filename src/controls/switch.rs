//! An on/off switch.

use blit::{Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, Justify, flex};

use crate::{KitContext, paint, theme};

blit::builder! {
    /// A track with a knob that slides to the end when `value` is on, and
    /// flips it when clicked. Returns whether it flipped.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/switch.md")]
    pub struct Switch<'a> {
        new(value: &'a mut bool),
        /// Text beside the switch, which can be clicked too.
        #[into]
        text: Option<&'a str> = None,
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for Switch<'_> {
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
        let height = theme.text_size + 2.0;
        let knob = height - 4.0;
        let track = if on {
            theme.accent_fill(self.enabled)
        } else if press.hovered {
            theme.control_hover
        } else {
            theme.control
        };
        {
            let justify = if on { Justify::End } else { Justify::Start };
            let mut body = row
                .child()
                .constrain(paint::exactly(height * 1.8, height))
                .layout(flex::row().align(Align::Center).justify(justify))
                .pad(Sides::all(2.0));
            body.insert(paint::frame(
                track,
                theme.border,
                theme.border_width,
                height / 2.0,
            ));
            let face = if on {
                theme.accent_mark(self.enabled)
            } else {
                theme.text_weak
            };
            body.child()
                .constrain(paint::exactly(knob, knob))
                .insert(paint::frame(face, face, 0.0, knob / 2.0));
        }
        if let Some(text) = self.text {
            let color = if self.enabled {
                theme.text
            } else {
                theme.text_weak
            };
            paint::whole(&mut row, text, theme.text_size, color);
        }
        press.clicked
    }
}
