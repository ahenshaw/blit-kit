//! A thin line between things.

use blit::{Fit, Size, Ui, Widget};

use crate::{KitContext, paint, theme};

blit::builder! {
    /// A line across the space it is given, or down it if
    /// [vertical](Self::vertical), in the theme's border color.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/separator.md")]
    pub struct Separator {
        new(),
        vertical: bool = false,
    }
}

impl<C: KitContext> Widget<C> for Separator {
    type Response = ();

    fn build(self, mut ui: Ui<'_, C>) {
        let theme = &theme::of(&ui);
        let (thickness, vertical) = (theme.border_width.max(1.0), self.vertical);
        // With nothing to stretch to, a vertical line is as tall as a line
        // of text, so it reads between the buttons of a toolbar.
        let line = theme.text_size * 1.3;
        // As long as there is room for, and as thick as the theme's border.
        ui.measure(move |_, constraints: blit::Constraints<f32>| {
            let along = |max: f32| if max.is_finite() { max } else { 0.0 };
            if vertical {
                let length = along(constraints.max.height).max(line);
                Fit::new(Size::new(thickness, 0.0), Size::new(thickness, length))
            } else {
                let length = along(constraints.max.width);
                Fit::new(Size::new(0.0, thickness), Size::new(length, thickness))
            }
        });
        ui.insert(paint::frame(theme.border, theme.border, 0.0, 0.0));
    }
}
