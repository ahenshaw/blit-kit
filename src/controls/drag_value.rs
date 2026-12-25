//! A number changed by dragging.

use alloc::format;

use blit::{Axis, ContactId, InteractCx, Sides, Ui, Widget};
use blit_widget::interact::{self, drag};
use blit_widget::layout::{Align, Justify, flex};

use crate::{KitContext, paint, theme};

blit::builder! {
    /// A number in a field that changes as it is dragged sideways, by
    /// `speed` a pixel. It follows the pointer from where the drag began, so
    /// going past a limit and back returns to the same number. The value
    /// keeps the fractions a slow drag adds; only what is shown is rounded. Returns whether it changed.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/drag-value.md")]
    pub struct DragValue<'a> {
        new(value: &'a mut f64),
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
        let theme = &theme::of(&ui);
        let (press, drag) = if self.enabled {
            (
                ui.interact(interact::press()),
                ui.interact(ValueDrag { value: *self.value }),
            )
        } else {
            Default::default()
        };
        let mut changed = false;
        if drag.moved {
            let next = dragged(drag.start, drag.distance, self.speed, self.min, self.max);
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

/// blit's sideways drag, remembering the value it started from.
#[derive(Clone, Copy)]
struct ValueDrag {
    /// The value now, which a drag that starts takes as its start.
    value: f64,
}

/// The drag in progress: who is dragging, the value it started from and how
/// far it has gone.
#[derive(Clone, Copy, Default)]
struct ValueDragState {
    contact: Option<ContactId>,
    start: f64,
    distance: f64,
}

#[derive(Clone, Copy, Default)]
struct ValueDragResponse {
    active: bool,
    /// The pointer moved in this frame.
    moved: bool,
    start: f64,
    /// Pixels from where the drag began.
    distance: f64,
}

impl<C: blit_widget::Context<Scalar = f32>> blit::Interact<C> for ValueDrag {
    type State = ValueDragState;
    type Response = ValueDragResponse;

    fn update(&self, state: &mut ValueDragState, cx: &mut InteractCx<'_, f32>) -> Self::Response {
        let sideways = interact::drag().axis(Axis::Horizontal);
        let drag: drag::Response<f32> =
            blit::Interact::<C>::update(&sideways, &mut state.contact, cx);
        if drag.activated {
            state.start = self.value;
            state.distance = 0.0;
        }
        state.distance += f64::from(drag.delta.x);
        ValueDragResponse {
            active: drag.active,
            moved: drag.delta.x != 0.0,
            start: state.start,
            distance: state.distance,
        }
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
