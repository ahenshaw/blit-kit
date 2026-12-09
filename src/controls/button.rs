//! A push button.

use blit::{Sides, Ui, Widget};
use blit_widget::interact::{self, press};
use blit_widget::layout::{Align, Justify, flex};

use crate::theme::{State, mix};
use crate::{KitContext, Theme, paint};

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
    pub struct Button<'a> {
        new(theme: &'a Theme, text: &'a str),
        variant: ButtonVariant = ButtonVariant::Default,
        /// Drawn dim, and never clicked.
        enabled: bool = true,
        /// Lit as if on, like the current tab or a pressed toggle.
        selected: bool = false,
    }
}

impl<C: KitContext> Widget<C> for Button<'_> {
    type Response = press::Response;

    fn build(self, mut ui: Ui<'_, C>) -> press::Response {
        let theme = self.theme;
        let press = if self.enabled {
            ui.interact(interact::press())
        } else {
            press::Response::default()
        };
        let state = State::of(&press, self.enabled).selected(self.selected);
        let (fill, outline, text) = colors(theme, self.variant, state);
        let mut body = ui
            .constrain(paint::at_least_tall(theme.control_height))
            .layout(flex::row().align(Align::Center).justify(Justify::Center))
            .pad(Sides::xy(theme.padding_x, theme.padding_y));
        body.insert(paint::frame(
            fill,
            outline,
            theme.border_width,
            theme.radius,
        ));
        paint::whole(&mut body, self.text, theme.text_size, text);
        press
    }
}

/// A button's face, outline and label color.
pub(crate) fn colors(
    theme: &Theme,
    variant: ButtonVariant,
    state: State,
) -> (
    blit_gui::color::Color,
    blit_gui::color::Color,
    blit_gui::color::Color,
) {
    use blit_gui::color::Color;
    let label = theme.control_text(state);
    match variant {
        ButtonVariant::Default => (theme.control_fill(state), theme.border, label),
        ButtonVariant::Primary => {
            let fill = if !state.enabled {
                mix(theme.accent, theme.surface, 0.6)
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
