//! A box to group things in.

use blit::Ui;
use blit::state::NoLayout;
use blit_gui::color::Color;
use blit_widget::layout::{Align, flex};

use crate::{Flex, KitContext, paint, theme};

blit::builder! {
    /// A column on the theme's surface color, outlined and padded, holding
    /// whatever [`show`](Self::show) puts in it.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/panel.md")]
    pub struct Panel {
        new(),
        /// A color of its own, in place of the theme's surface.
        #[into]
        fill: Option<Color> = None,
        outline: bool = true,
        padding: f32 = 8.0,
        /// Space between the things in it; the theme's gap if not given.
        #[into]
        gap: Option<f32> = None,
    }
}

impl Panel {
    pub fn show<C, S, R>(self, ui: Ui<'_, C, S>, content: impl FnOnce(&mut Flex<'_, C>) -> R) -> R
    where
        C: KitContext,
        S: NoLayout,
    {
        let theme = &theme::of(&ui);
        let mut column = ui
            .layout(
                flex::column()
                    .gap(self.gap.unwrap_or(theme.gap))
                    .align(Align::Stretch),
            )
            .pad(self.padding);
        let outline = if self.outline {
            theme.border
        } else {
            Color::TRANSPARENT
        };
        column.insert(paint::frame(
            self.fill.unwrap_or(theme.surface),
            outline,
            theme.border_width,
            theme.radius * 2.0,
        ));
        content(&mut column)
    }
}
