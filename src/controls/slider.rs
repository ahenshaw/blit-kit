//! A value along a track.

use alloc::format;

use blit::{Axis, LogicalRect, Ui, Widget};
use blit_gui::rectangle::Rectangle;
use blit_gui::style::BorderRadius;
use blit_widget::interact;
use blit_widget::layout::{Align, flex};

use crate::{KitContext, paint, theme};

blit::builder! {
    /// A knob on a track from `min` to `max`. Pressing the track moves the
    /// knob there, and dragging carries it along. Returns whether `value`
    /// changed, which it never does if the range is infinite or NaN.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/slider.md")]
    pub struct Slider<'a> {
        new(value: &'a mut f32, min: f32, max: f32),
        /// Values snap to steps of this counted up from `min`; 0 for none.
        step: f32 = 0.0,
        /// The track's length.
        width: f32 = 160.0,
        /// Show the value after the track.
        show_value: bool = true,
        /// Digits after the point in the value shown.
        decimals: usize = 2,
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for Slider<'_> {
    type Response = bool;

    fn build(self, ui: Ui<'_, C>) -> bool {
        let theme = &theme::of(&ui);
        let (min, max) = (self.min, self.max);
        let mut row = ui.layout(flex::row().gap(theme.gap).align(Align::Center));
        let knob = theme.text_size;
        let mut changed = false;
        {
            let mut track = row
                .child()
                .constrain(paint::exactly(self.width, theme.control_height));
            // The press sets the value at once. The drag carries it on, as a
            // press by touch ends when the finger moves.
            let (press, drag) = if self.enabled {
                (
                    track.interact(interact::press()),
                    track.interact(interact::drag().axis(Axis::Horizontal)),
                )
            } else {
                Default::default()
            };
            let ranged = (max - min).is_finite();
            if ranged && (press.active || drag.active || drag.released) {
                let pointer = if drag.active || drag.released {
                    Some(drag.position)
                } else {
                    press
                        .contact
                        .and_then(|contact| track.contact_position(contact))
                        .or_else(|| track.mouse_position())
                };
                if let (Some(pointer), Some(area)) = (pointer, track.area()) {
                    let next = value_at(pointer.x, area.x, area.width, knob, min, max, self.step);
                    if next != *self.value {
                        *self.value = next;
                        changed = true;
                    }
                }
            }
            let fraction = fraction_of(*self.value, min, max);
            let rail = theme.field;
            let fill = if self.enabled {
                theme.accent
            } else {
                theme.text_weak
            };
            // Light on either theme, so it stands off the track: near-white
            // on dark, white and outlined on light.
            let lit = press.active || drag.active || press.hovered;
            let face = match (theme.is_dark(), lit) {
                (true, true) => theme.text,
                (true, false) => crate::theme::mix(theme.text, theme.surface, 0.15),
                (false, true) => theme.control_hover,
                (false, false) => blit_gui::color::Color::WHITE,
            };
            let outline = theme.border;
            track.paint(move |cx, area| {
                let context = cx.context_mut();
                let thickness = 4.0;
                let y = area.y + (area.height - thickness) / 2.0;
                let travel = (area.width - knob).max(0.0);
                let center = area.x + knob / 2.0 + travel * fraction;
                let round = BorderRadius::all(thickness / 2.0);
                Rectangle::new()
                    .background(rail)
                    .radius(round)
                    .paint(LogicalRect::new(area.x, y, area.width, thickness), context);
                Rectangle::new().background(fill).radius(round).paint(
                    LogicalRect::new(area.x, y, center - area.x, thickness),
                    context,
                );
                let top = area.y + (area.height - knob) / 2.0;
                paint::frame(face, outline, 1.0, knob / 2.0).paint(
                    LogicalRect::new(center - knob / 2.0, top, knob, knob),
                    context,
                );
            });
        }
        if self.show_value {
            let text = format!("{:.*}", self.decimals, *self.value);
            paint::whole(&mut row, &text, theme.small_size, theme.text_weak);
        }
        changed
    }
}

/// Where `value` sits between `min` and `max`, from 0 to 1.
fn fraction_of(value: f32, min: f32, max: f32) -> f32 {
    let span = max - min;
    if span == 0.0 || !span.is_finite() || value.is_nan() {
        return 0.0;
    }
    ((value - min) / span).clamp(0.0, 1.0)
}

/// The value under a pointer at `x` on a track starting at `left` and
/// `width` long, whose knob is `knob` across: the knob's center follows the
/// pointer, so the ends are reachable.
fn value_at(x: f32, left: f32, width: f32, knob: f32, min: f32, max: f32, step: f32) -> f32 {
    let travel = (width - knob).max(f32::EPSILON);
    let t = ((x - left - knob / 2.0) / travel).clamp(0.0, 1.0);
    let raw = min + (max - min) * t;
    let snapped = paint::snap(f64::from(raw - min), f64::from(step)) as f32 + min;
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    snapped.clamp(lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knob_center_follows_the_pointer_and_the_ends_are_reachable() {
        // A 100 wide track at 10, knob 10 across: the center travels 15..105.
        assert_eq!(value_at(15.0, 10.0, 100.0, 10.0, 0.0, 1.0, 0.0), 0.0);
        assert_eq!(value_at(105.0, 10.0, 100.0, 10.0, 0.0, 1.0, 0.0), 1.0);
        assert_eq!(value_at(60.0, 10.0, 100.0, 10.0, 0.0, 1.0, 0.0), 0.5);
        assert_eq!(value_at(-50.0, 10.0, 100.0, 10.0, 0.0, 1.0, 0.0), 0.0);
        assert_eq!(value_at(500.0, 10.0, 100.0, 10.0, 0.0, 1.0, 0.0), 1.0);
    }

    #[test]
    fn steps_count_from_the_minimum_and_stay_in_range() {
        // 0.62 of the way from 1 to 11 is 7.2; steps of 2 from 1 give 7.
        assert_eq!(value_at(72.0, 10.0, 100.0, 10.0, 1.0, 11.0, 2.0), 7.0);
        // A step that overshoots the top is held to it.
        assert_eq!(value_at(105.0, 10.0, 100.0, 10.0, 0.0, 10.0, 4.0), 10.0);
    }

    #[test]
    fn a_reversed_or_empty_range_is_handled() {
        assert_eq!(value_at(105.0, 10.0, 100.0, 10.0, 1.0, 0.0, 0.0), 0.0);
        assert_eq!(fraction_of(0.25, 1.0, 0.0), 0.75);
        assert_eq!(fraction_of(3.0, 2.0, 2.0), 0.0);
        assert_eq!(fraction_of(0.5, 0.0, f32::NAN), 0.0);
        assert_eq!(fraction_of(f32::NAN, 0.0, 1.0), 0.0);
    }
}
