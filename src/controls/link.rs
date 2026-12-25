//! Text that can be clicked.

use blit::{Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, flex};

use crate::theme::{READABLE, legible, mix};
use crate::{KitContext, Theme, paint};

blit::builder! {
    /// A line of text in the accent that brightens under the pointer, like
    /// a link. Returns whether it was clicked.
    pub struct Link<'a> {
        new(theme: &'a Theme, text: &'a str),
    }
}

impl<C: KitContext> Widget<C> for Link<'_> {
    type Response = bool;

    fn build(self, mut ui: Ui<'_, C>) -> bool {
        let theme = self.theme;
        let press = ui.interact(interact::press());
        let color = if press.hovered {
            theme.text
        } else {
            let tinted = mix(theme.text, theme.accent, 0.6);
            legible(tinted, theme.text, theme.surface, READABLE)
        };
        let mut row = ui.layout(flex::row().align(Align::Center));
        paint::line(&mut row, self.text, theme.text_size, color);
        press.clicked
    }
}
