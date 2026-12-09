//! A number changed by dragging.

use alloc::format;

use blit::{Axis, Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, Justify, flex};

use crate::{KitContext, Theme, paint};

blit::builder! {
    /// A number in a field that changes as it is dragged sideways, by
    /// `speed` a pixel. The value keeps the fractions a slow drag adds;
    /// only what is shown is rounded. Returns whether it changed.
    pub struct DragValue<'a> {
        new(theme: &'a Theme, value: &'a mut f64),
        speed: f64 = 1.0,
        min: f64 = f64::NEG_INFINITY,
        max: f64 = f64::INFINITY,
        /// Digits after the point shown.
        decimals: usize = 0,
        prefix: &'a str = "",
        suffix: &'a str = "",
        width: f32 = 80.0,
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for DragValue<'_> {
    type Response = bool;

    fn build(self, mut ui: Ui<'_, C>) -> bool {
        let theme = self.theme;
        let (press, drag) = if self.enabled {
            (
                ui.interact(interact::press()),
                ui.interact(interact::drag().axis(Axis::Horizontal)),
            )
        } else {
            Default::default()
        };
        let mut changed = false;
        if drag.active || drag.deactivated {
            let next = dragged(
                *self.value,
                f64::from(drag.delta.x),
                self.speed,
                self.min,
                self.max,
            );
            if next != *self.value {
                *self.value = next;
                changed = true;
            }
        }
        let fill = if drag.active {
            theme.control_active
        } else if press.hovered {
            theme.control_hover
        } else {
            theme.field
        };
        let outline = if drag.active {
            theme.accent
        } else {
            theme.border
        };
        let mut body = ui
            .constrain(paint::exactly(self.width, theme.control_height))
            .layout(flex::row().align(Align::Center).justify(Justify::Center))
            .pad(Sides::xy(theme.padding_y, 0.0));
        body.insert(paint::frame(
            fill,
            outline,
            theme.border_width,
            theme.radius,
        ));
        let text = format!(
            "{}{:.*}{}",
            self.prefix, self.decimals, *self.value, self.suffix
        );
        let color = if self.enabled {
            theme.text
        } else {
            theme.text_weak
        };
        paint::line(&mut body, &text, theme.text_size, color);
        changed
    }
}

/// `value` moved by a drag of `dx` pixels, held to `min..=max`.
fn dragged(value: f64, dx: f64, speed: f64, min: f64, max: f64) -> f64 {
    let next = value + dx * speed;
    if min <= max {
        next.clamp(min, max)
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::dragged;

    #[test]
    fn a_drag_moves_by_speed_a_pixel_and_stays_in_range() {
        assert_eq!(
            dragged(1.0, 10.0, 0.5, f64::NEG_INFINITY, f64::INFINITY),
            6.0
        );
        assert_eq!(dragged(1.0, -10.0, 0.5, 0.0, 10.0), 0.0);
        assert_eq!(dragged(9.0, 10.0, 1.0, 0.0, 10.0), 10.0);
        // Fractions are kept, not rounded away.
        assert_eq!(dragged(1.0, 1.0, 0.1, 0.0, 10.0), 1.1);
    }
}
