//! Drawing shared by the widgets.

use blit::{Constraints, LogicalRect, Size};
use blit_gui::color::Color;
use blit_gui::path::{PathBuilder, Stroke};
use blit_gui::rectangle::Rectangle;
use blit_gui::style::{Border, BorderRadius};
use blit_gui::text::{Text, TextOptions, TextOverflow, TextStyle, VerticalAlign};

use crate::{Flex, KitContext};

pub(crate) fn style(size: f32, color: Color) -> TextStyle<'static> {
    TextStyle::new().size(size).color(color)
}

/// One line of text in a child of `parent`, cut short with an ellipsis if
/// there is no room.
pub(crate) fn line<C: KitContext>(parent: &mut Flex<'_, C>, text: &str, size: f32, color: Color) {
    let options = TextOptions::new()
        .max_lines(1)
        .overflow(TextOverflow::Ellipsis)
        .vertical_align(VerticalAlign::Center);
    parent
        .child()
        .insert(Text::new(text).style(style(size, color)).options(options));
}

/// One line of text as wide as it needs: a control's label, which is never
/// cut short.
pub(crate) fn whole<C: KitContext>(parent: &mut Flex<'_, C>, text: &str, size: f32, color: Color) {
    parent
        .child()
        .insert(Text::new(text).style(style(size, color)));
}

/// A filled box with an outline, as a node's background.
pub(crate) fn frame(fill: Color, outline: Color, width: f32, radius: f32) -> Rectangle<'static> {
    let rectangle = Rectangle::new()
        .background(fill)
        .radius(BorderRadius::all(radius));
    if width > 0.0 && outline.alpha > 0 {
        rectangle.border(Border::solid(width, outline))
    } else {
        rectangle
    }
}

/// Which way an arrow points.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arrow {
    Down,
    Right,
}

/// A small filled triangle in a child of `parent`, `size` across: the arrow
/// of a dropdown or a collapsing header. Drawn, not set in a font, so it
/// looks the same whatever the font has.
pub(crate) fn arrow<C: KitContext>(
    parent: &mut Flex<'_, C>,
    arrow: Arrow,
    size: f32,
    color: Color,
) {
    let mut ui = parent.child().constrain(exactly(size, size));
    ui.paint(move |cx, area| {
        let (w, h) = (area.width, area.height);
        let (x, y) = (area.x, area.y);
        let mut path = PathBuilder::new();
        match arrow {
            Arrow::Down => {
                path.move_to(x + w * 0.15, y + h * 0.3)
                    .line_to(x + w * 0.85, y + h * 0.3)
                    .line_to(x + w * 0.5, y + h * 0.75);
            }
            Arrow::Right => {
                path.move_to(x + w * 0.3, y + h * 0.15)
                    .line_to(x + w * 0.75, y + h * 0.5)
                    .line_to(x + w * 0.3, y + h * 0.85);
            }
        }
        path.close();
        path.path().fill(color).paint(cx.context_mut());
    });
}

/// A tick across `area`, as a checked box shows.
pub(crate) fn tick<C: KitContext>(area: LogicalRect, width: f32, color: Color, context: &mut C) {
    let (x, y, w, h) = (area.x, area.y, area.width, area.height);
    let mut path = PathBuilder::new();
    path.move_to(x + w * 0.22, y + h * 0.52)
        .line_to(x + w * 0.42, y + h * 0.72)
        .line_to(x + w * 0.78, y + h * 0.30);
    path.path()
        .fill(color)
        .stroke(Stroke::new(width))
        .paint(context);
}

/// Constraints that hold a node at exactly `width` by `height`.
pub(crate) fn exactly(width: f32, height: f32) -> Constraints<f32> {
    let size = Size::new(width, height);
    Constraints {
        min: size,
        max: size,
    }
}

/// Constraints that keep a node at least `height` tall.
pub(crate) fn at_least_tall(height: f32) -> Constraints<f32> {
    Constraints {
        min: Size::new(0.0, height),
        max: Size::uniform(f32::INFINITY),
    }
}

/// The largest whole number not above `x`, which `core` does not offer.
pub(crate) fn floor(x: f64) -> f64 {
    let truncated = x as i64 as f64;
    if truncated > x {
        truncated - 1.0
    } else {
        truncated
    }
}

/// `x` to the nearest multiple of `step`, or `x` if `step` is not positive
/// and finite.
pub(crate) fn snap(x: f64, step: f64) -> f64 {
    if step > 0.0 && step.is_finite() {
        floor(x / step + 0.5) * step
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_and_snap_work_without_std() {
        assert_eq!(floor(2.7), 2.0);
        assert_eq!(floor(-2.2), -3.0);
        assert_eq!(floor(-2.0), -2.0);
        assert_eq!(snap(0.26, 0.25), 0.25);
        assert_eq!(snap(0.38, 0.25), 0.5);
        assert_eq!(snap(-0.38, 0.25), -0.5);
        assert_eq!(snap(1.234, 0.0), 1.234);
        assert_eq!(snap(1.234, f64::NAN), 1.234);
        assert_eq!(snap(1.234, f64::INFINITY), 1.234);
    }
}
