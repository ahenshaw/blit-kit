//! How far along something is.

use blit::{LogicalRect, Ui, Widget};
use blit_gui::rectangle::Rectangle;
use blit_gui::style::BorderRadius;

use crate::{KitContext, paint, theme};

blit::builder! {
    /// A bar filled `fraction` of the way, from 0 to 1, in the accent.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/progress-bar.md")]
    pub struct ProgressBar {
        new(fraction: f32),
        width: f32 = 160.0,
        height: f32 = 6.0,
    }
}

impl<C: KitContext> Widget<C> for ProgressBar {
    type Response = ();

    fn build(self, ui: Ui<'_, C>) {
        let theme = &theme::of(&ui);
        let fraction = if self.fraction.is_nan() {
            0.0
        } else {
            self.fraction.clamp(0.0, 1.0)
        };
        let (track, fill, radius) = (theme.field, theme.accent, self.height / 2.0);
        let mut ui = ui.constrain(paint::exactly(self.width, self.height));
        ui.paint(move |cx, area| {
            let context = cx.context_mut();
            Rectangle::new()
                .background(track)
                .radius(BorderRadius::all(radius))
                .paint(area, context);
            if fraction > 0.0 {
                let done = LogicalRect::new(area.x, area.y, area.width * fraction, area.height);
                Rectangle::new()
                    .background(fill)
                    .radius(BorderRadius::all(radius))
                    .paint(done, context);
            }
        });
    }
}
