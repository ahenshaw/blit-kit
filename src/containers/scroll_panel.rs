//! A column that scrolls.

use blit::Ui;
use blit::state::NoLayout;
use blit_widget::scroll::Scroll;

use crate::{KitContext, Theme, paint};

/// How far a [`ScrollPanel`] is scrolled, kept by the caller between frames.
pub type ScrollState = blit_widget::scroll::ScrollState<f32>;

blit::builder! {
    /// `blit-widget`'s scroll area, with a thin thumb in the theme's colors
    /// that floats over the content and darkens while held.
    pub struct ScrollPanel<'a> {
        new(theme: &'a Theme, state: &'a mut ScrollState),
        /// How far one notch of the wheel goes, against blit's default.
        speed: f32 = 1.5,
        /// The scrollbar's width.
        bar: f32 = 8.0,
    }
}

impl ScrollPanel<'_> {
    pub fn show<C, S>(self, ui: Ui<'_, C, S>, content: impl FnOnce(Ui<'_, C>))
    where
        C: KitContext,
        S: NoLayout,
    {
        let theme = self.theme;
        let (thumb, held, radius, bar) = (theme.border, theme.text_weak, theme.radius, self.bar);
        Scroll::new(self.state)
            .scroll_speed(self.speed)
            .minimum_thumb_extent(24.0)
            .floating(true)
            .begin(ui)
            .content(content)
            .scrollbar(
                move |ui| {
                    ui.constrain(blit::Constraints {
                        min: blit::Size::uniform(bar),
                        max: blit::Size::uniform(f32::INFINITY),
                    });
                },
                move |ui, active| {
                    let fill = if active { held } else { thumb };
                    ui.layout(())
                        .pad(2.0)
                        .child()
                        .insert(paint::frame(fill, fill, 0.0, radius));
                },
            );
    }
}
