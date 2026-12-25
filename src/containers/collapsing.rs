//! A section that can be folded away.

use blit::state::NoLayout;
use blit::{Sides, Ui};
use blit_widget::interact;
use blit_widget::layout::{Align, flex};

use crate::paint::Arrow;
use crate::{Flex, KitContext, paint, theme};

blit::builder! {
    /// A header with an arrow that opens and closes what is below it.
    /// Whether it is open is `open`, which the caller keeps.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/collapsing.md")]
    pub struct Collapsing<'a> {
        new(title: &'a str, open: &'a mut bool),
        /// How far the body is set in from the header.
        indent: f32 = 12.0,
    }
}

impl Collapsing<'_> {
    /// Build the header, and the body with `content` if open. Returns what
    /// `content` did, or `None` if the section is closed.
    pub fn show<C, S, R>(
        self,
        ui: Ui<'_, C, S>,
        content: impl FnOnce(&mut Flex<'_, C>) -> R,
    ) -> Option<R>
    where
        C: KitContext,
        S: NoLayout,
    {
        let theme = &theme::of(&ui);
        let mut column = ui.layout(flex::column().align(Align::Stretch));
        {
            let mut header = column.child();
            let press = header.interact(interact::press());
            if press.clicked {
                *self.open = !*self.open;
            }
            let mut row = header
                .layout(flex::row().gap(theme.gap).align(Align::Center))
                .pad(Sides::xy(2.0, theme.padding_y));
            if press.hovered {
                row.insert(paint::frame(
                    theme.control_hover,
                    theme.control_hover,
                    0.0,
                    theme.radius,
                ));
            }
            let arrow = if *self.open {
                Arrow::Down
            } else {
                Arrow::Right
            };
            paint::arrow(&mut row, arrow, theme.small_size, theme.text_weak);
            paint::line(&mut row, self.title, theme.text_size, theme.text);
        }
        if !*self.open {
            return None;
        }
        let mut body = column
            .child()
            .layout(flex::column().gap(theme.gap).align(Align::Stretch))
            .pad(Sides::new().left(self.indent).top(theme.padding_y));
        Some(content(&mut body))
    }
}
