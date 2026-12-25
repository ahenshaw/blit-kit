//! A push button.

use blit::{Sides, Ui, Widget};
use blit_gui::color::Color;
use blit_widget::interact::{self, press};
use blit_widget::layout::{Align, Justify, flex};

use crate::theme::{State, mix};
use crate::{Flex, KitContext, Theme, paint, theme};

/// How much a button stands out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The theme's control face, outlined.
    #[default]
    Default,
    /// Filled with the accent: the one action a view is for.
    Primary,
    /// No face until the pointer is over it, for toolbars and lists.
    Subtle,
}

blit::builder! {
    /// A button with a text label, as wide as the label and at least the
    /// theme's control height. Returns blit's press response; `clicked` is
    /// the one to act on.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/button.md")]
    pub struct Button<'a> {
        new(text: &'a str),
        variant: ButtonVariant = ButtonVariant::Default,
        /// Drawn dim, and never clicked.
        enabled: bool = true,
        /// Lit as if on, like the current tab or a pressed toggle.
        selected: bool = false,
        /// Put the label at the left, not in the middle, for a column of
        /// wide buttons. A label with no room is cut short with an ellipsis.
        left_aligned: bool = false,
    }
}

impl<C: KitContext> Widget<C> for Button<'_> {
    type Response = press::Response;

    fn build(self, ui: Ui<'_, C>) -> press::Response {
        let (text, size) = (self.text, theme::of(&ui).text_size);
        if self.left_aligned {
            self.face(ui, |body, color| paint::line(body, text, size, color))
        } else {
            self.face(ui, |body, color| paint::whole(body, text, size, color))
        }
    }
}

impl Button<'_> {
    /// The button around `label`, which is given the color to draw in.
    fn face<C: KitContext>(
        self,
        mut ui: Ui<'_, C>,
        label: impl FnOnce(&mut Flex<'_, C>, Color),
    ) -> press::Response {
        let theme = &theme::of(&ui);
        let press = if self.enabled {
            ui.interact(interact::press())
        } else {
            press::Response::default()
        };
        let state = State::of(&press, self.enabled).selected(self.selected);
        let (fill, outline, text) = colors(theme, self.variant, state);
        let justify = if self.left_aligned {
            Justify::Start
        } else {
            Justify::Center
        };
        let mut body = ui
            .constrain(paint::at_least_tall(theme.control_height))
            .layout(flex::row().align(Align::Center).justify(justify))
            .pad(Sides::xy(theme.padding_x, theme.padding_y));
        body.insert(paint::frame(
            fill,
            outline,
            theme.border_width,
            theme.radius,
        ));
        label(&mut body, text);
        press
    }
}

/// A button's face, outline and label color.
pub(crate) fn colors(theme: &Theme, variant: ButtonVariant, state: State) -> (Color, Color, Color) {
    let label = theme.control_text(state);
    match variant {
        ButtonVariant::Default => (theme.control_fill(state), theme.border, label),
        ButtonVariant::Primary => {
            let fill = if !state.enabled {
                theme.accent_fill(false)
            } else if state.pressed {
                mix(theme.accent, Color::BLACK, 0.2)
            } else if state.hovered {
                mix(theme.accent, Color::WHITE, 0.15)
            } else {
                theme.accent
            };
            let text = if state.enabled {
                theme.on_accent
            } else {
                label
            };
            (fill, fill, text)
        }
        ButtonVariant::Subtle => {
            let fill = if state.pressed || state.hovered || state.selected {
                theme.control_fill(state)
            } else {
                Color::TRANSPARENT
            };
            (fill, Color::TRANSPARENT, label)
        }
    }
}

#[cfg(test)]
mod tests {
    use blit::input::Input;

    use super::*;
    use crate::testing::{Context, Harness};

    /// Where a label 20 wide starts in a button stretched to 200.
    fn label_x(theme: &Theme, left_aligned: bool) -> f32 {
        let mut h = Harness::new();
        let mut x = None;
        // The second frame sees where the first laid it out.
        for _ in 0..2 {
            h.frame(Input::None, |ui: Ui<'_, Context>| {
                let mut column = ui.layout(flex::column().align(Align::Start));
                let mut wide = column
                    .child()
                    .constrain(paint::exactly(200.0, theme.control_height))
                    .layout(flex::column().align(Align::Stretch));
                wide.child().build(|ui: Ui<'_, Context>| {
                    Button::new("")
                        .left_aligned(left_aligned)
                        .face(ui, |body, _| {
                            let label = body.child().constrain(paint::exactly(20.0, 10.0));
                            x = label.area().map(|area| area.x);
                        })
                });
            });
        }
        x.expect("the label was laid out")
    }

    #[test]
    fn a_label_is_centered_unless_left_aligned() {
        let theme = Theme::dark();
        assert_eq!(label_x(&theme, false), 90.0);
        assert_eq!(label_x(&theme, true), theme.padding_x);
    }
}
