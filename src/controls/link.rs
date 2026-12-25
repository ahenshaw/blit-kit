//! Text that can be clicked.

use blit::{Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, flex};

use crate::theme::{READABLE, legible, mix};
use crate::{KitContext, paint, theme};

blit::builder! {
    /// A line of text in the accent that brightens under the pointer, like
    /// a link. Returns whether it was clicked.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/link.md")]
    pub struct Link<'a> {
        new(text: &'a str),
        /// Drawn dim, and never clicked.
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for Link<'_> {
    type Response = bool;

    fn build(self, mut ui: Ui<'_, C>) -> bool {
        let theme = &theme::of(&ui);
        let press = if self.enabled {
            ui.interact(interact::press())
        } else {
            interact::press::Response::default()
        };
        let color = if !self.enabled {
            theme.text_weak
        } else if press.hovered {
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
