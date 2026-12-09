//! The colors and sizes every widget draws with.
//!
//! A [`Theme`] is plain data, passed to each widget by reference, as blit
//! asks of anything that lasts beyond a frame. Start from [`Theme::dark`],
//! [`Theme::light`] or [`Theme::from_background`], then change any field.

use blit_gui::color::Color;

/// Colors and sizes for every widget in the kit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Behind everything: the window.
    pub background: Color,
    /// Panels, cards and popups, one step off the background.
    pub surface: Color,
    /// Outlines and separators.
    pub border: Color,
    /// A button's face.
    pub control: Color,
    /// A control under the pointer.
    pub control_hover: Color,
    /// A control being pressed.
    pub control_active: Color,
    /// Where a value goes: a text field, a slider's track, an empty checkbox.
    pub field: Color,
    pub text: Color,
    /// Hints, placeholders and anything disabled.
    pub text_weak: Color,
    /// What is on, chosen or focused.
    pub accent: Color,
    /// Text and marks drawn on the accent.
    pub on_accent: Color,
    pub warning: Color,
    pub error: Color,

    pub text_size: f32,
    pub small_size: f32,
    pub heading_size: f32,
    /// Corner radius of controls.
    pub radius: f32,
    pub border_width: f32,
    /// The height of a button, a field or a dropdown.
    pub control_height: f32,
    /// Space between a control's edge and its label, across and down.
    pub padding_x: f32,
    pub padding_y: f32,
    /// Space between the parts of a widget, like a checkbox and its label.
    pub gap: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

const ACCENT: Color = Color::rgb(0x47, 0x72, 0xB3);

impl Theme {
    /// Light text on dark gray.
    pub fn dark() -> Self {
        Self::from_background(Color::rgb(0x1D, 0x1D, 0x1D))
    }

    /// Dark text on light gray.
    pub fn light() -> Self {
        Self::from_background(Color::rgb(0xF0, 0xF0, 0xF0))
    }

    /// A theme worked out from the window's color: surfaces step away from
    /// it, lighter on a dark background and darker on a light one, and text
    /// takes whichever of near-white and near-black reads on it.
    pub fn from_background(background: Color) -> Self {
        let dark = luminance(background) < 0.5;
        let step = if dark { 1 } else { -1 };
        let surface = shift(background, 0x0E * step);
        let text = if dark {
            Color::rgb(0xE6, 0xE6, 0xE6)
        } else {
            Color::rgb(0x1E, 0x1E, 0x1E)
        };
        Self {
            background,
            surface,
            border: shift(surface, 0x18 * step),
            control: shift(surface, 0x14 * step),
            control_hover: shift(surface, 0x24 * step),
            control_active: shift(surface, 0x32 * step),
            field: shift(surface, -0x08 * step),
            text,
            text_weak: mix(text, surface, 0.45),
            accent: ACCENT,
            on_accent: Color::WHITE,
            warning: if dark {
                Color::rgb(0xE0, 0xA0, 0x40)
            } else {
                Color::rgb(0x9A, 0x60, 0x00)
            },
            error: if dark {
                Color::rgb(0xE8, 0x7C, 0x6A)
            } else {
                Color::rgb(0xB0, 0x30, 0x20)
            },
            text_size: 14.0,
            small_size: 12.0,
            heading_size: 18.0,
            radius: 3.0,
            border_width: 1.0,
            control_height: 26.0,
            padding_x: 10.0,
            padding_y: 4.0,
            gap: 6.0,
        }
    }

    /// This theme with another accent.
    pub fn with_accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self.on_accent = if luminance(accent) < 0.6 {
            Color::WHITE
        } else {
            Color::BLACK
        };
        self
    }

    /// Whether text is light on a dark background.
    pub fn is_dark(&self) -> bool {
        luminance(self.background) < 0.5
    }

    /// The fill of a control in the state it is in.
    pub fn control_fill(&self, state: State) -> Color {
        if !state.enabled {
            mix(self.control, self.surface, 0.5)
        } else if state.pressed {
            self.control_active
        } else if state.selected {
            mix(self.control, self.accent, 0.6)
        } else if state.hovered {
            self.control_hover
        } else {
            self.control
        }
    }

    /// The color of a control's label in the state it is in.
    pub fn control_text(&self, state: State) -> Color {
        if state.enabled {
            self.text
        } else {
            self.text_weak
        }
    }
}

/// What a control is doing this frame, for the theme to color it by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
    /// On, chosen, or the current tab.
    pub selected: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            enabled: true,
            hovered: false,
            pressed: false,
            selected: false,
        }
    }
}

impl State {
    /// The state blit's press interaction reports, for a control that is
    /// `enabled`.
    pub fn of(press: &blit_widget::interact::press::Response, enabled: bool) -> Self {
        Self {
            enabled,
            hovered: enabled && press.hovered,
            pressed: enabled && press.active,
            selected: false,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// `color` with each channel moved by `by`, clamped.
pub fn shift(color: Color, by: i32) -> Color {
    let channel = |v: u8| (i32::from(v) + by).clamp(0, 255) as u8;
    Color::rgba(
        channel(color.red),
        channel(color.green),
        channel(color.blue),
        color.alpha,
    )
}

/// The color `t` of the way from `a` to `b`.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t + 0.5) as u8;
    Color::rgba(
        channel(a.red, b.red),
        channel(a.green, b.green),
        channel(a.blue, b.blue),
        channel(a.alpha, b.alpha),
    )
}

/// How light `color` looks, from 0 to 1. Rec. 601 weights, which are close
/// enough to choose between light and dark text and need no gamma.
pub fn luminance(color: Color) -> f32 {
    (0.299 * f32::from(color.red) + 0.587 * f32::from(color.green) + 0.114 * f32::from(color.blue))
        / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surfaces_step_away_from_the_background_either_way() {
        let dark = Theme::dark();
        assert!(dark.is_dark());
        assert!(luminance(dark.surface) > luminance(dark.background));
        assert!(luminance(dark.text) > 0.8);

        let light = Theme::light();
        assert!(!light.is_dark());
        assert!(luminance(light.surface) < luminance(light.background));
        assert!(luminance(light.text) < 0.2);
    }

    #[test]
    fn a_control_is_colored_by_what_it_is_doing() {
        let theme = Theme::dark();
        let idle = State::default();
        let hovered = State {
            hovered: true,
            ..idle
        };
        let pressed = State {
            hovered: true,
            pressed: true,
            ..idle
        };
        let disabled = State {
            enabled: false,
            hovered: true,
            ..idle
        };
        assert_eq!(theme.control_fill(idle), theme.control);
        assert_eq!(theme.control_fill(hovered), theme.control_hover);
        assert_eq!(theme.control_fill(pressed), theme.control_active);
        assert_ne!(theme.control_fill(disabled), theme.control_hover);
        assert_eq!(theme.control_text(disabled), theme.text_weak);
    }

    #[test]
    fn mixing_lands_between_and_clamps() {
        let (a, b) = (Color::rgb(0, 0, 0), Color::rgb(200, 100, 50));
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.5), Color::rgb(100, 50, 25));
        assert_eq!(mix(a, b, 7.0), b);
        assert_eq!(shift(Color::rgb(250, 3, 9), 10), Color::rgb(255, 13, 19));
    }

    #[test]
    fn text_on_the_accent_reads() {
        assert_eq!(Theme::dark().on_accent, Color::WHITE);
        let yellow = Theme::dark().with_accent(Color::rgb(0xF5, 0xD0, 0x40));
        assert_eq!(yellow.on_accent, Color::BLACK);
    }
}
