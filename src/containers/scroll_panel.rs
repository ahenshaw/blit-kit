//! A column that scrolls.

use blit::state::NoLayout;
use blit::{LogicalRect, Sides, Ui};
use blit_widget::scroll::Scroll;

use crate::{KitContext, paint, theme};

/// How far a [`ScrollPanel`] is scrolled, kept by the caller between frames.
pub type ScrollState = blit_widget::scroll::ScrollState<f32>;

blit::builder! {
    /// `blit-widget`'s scroll area, with a thin thumb in the theme's colors
    /// that floats over the content and darkens while held.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/scroll-panel.md")]
    pub struct ScrollPanel<'a> {
        new(state: &'a mut ScrollState),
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
        let theme = &theme::of(&ui);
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
                move |mut ui, active| {
                    let fill = if active { held } else { thumb };
                    ui.paint(move |cx, area| {
                        if let Some(area) = thumb_area(area) {
                            paint::frame(fill, fill, 0.0, radius).paint(area, cx.context_mut());
                        }
                    });
                },
            );
    }
}

/// Where to draw the thumb in the `area` blit gives it, or `None` when the
/// content fits and blit has shrunk the thumb to nothing.
fn thumb_area(area: LogicalRect) -> Option<LogicalRect> {
    const MARGIN: f32 = 2.0;
    (area.width > MARGIN * 2.0 && area.height > MARGIN * 2.0)
        .then(|| area.inset(Sides::all(MARGIN)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thumb_shrunk_to_nothing_is_not_drawn() {
        assert_eq!(thumb_area(LogicalRect::new(10.0, 96.0, 8.0, 0.0)), None);
        assert_eq!(
            thumb_area(LogicalRect::new(10.0, 0.0, 8.0, 24.0)),
            Some(LogicalRect::new(12.0, 2.0, 4.0, 20.0))
        );
    }
}
