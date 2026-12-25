//! The colors and sizes every widget draws with.
//!
//! A [`Theme`] is plain data. Start from [`Theme::dark`], [`Theme::light`]
//! or [`Theme::from_background`], then change any field. Widgets read it from
//! the blit context, through [`KitContext::theme`]; [`Themed`] adds one to
//! any context, and [`with_theme`] swaps it for part of a window.
#![doc = ""]
#![doc = include_str!("../docs/widgets/theme.md")]

use core::mem;
use core::panic::Location;

use blit::{FrameStore, FrameStoreMut, HasFrameStore, Paint, Rect, Scope, Ui};
use blit_gui::color::Color;
use blit_gui::text::TextSystem;

use crate::KitContext;

/// Colors and sizes for every widget in the kit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Window background.
    pub background: Color,
    /// Background of panels and popups.
    pub surface: Color,
    /// Outlines and separators.
    pub border: Color,
    /// Background of buttons and other controls.
    pub control: Color,
    /// Background of a hovered control.
    pub control_hover: Color,
    /// Background of a pressed control.
    pub control_active: Color,
    /// Background of text fields, slider tracks and empty checkboxes.
    pub field: Color,
    pub text: Color,
    /// Text of hints, placeholders and disabled controls.
    pub text_weak: Color,
    /// Color of selected and focused controls.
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
    /// Horizontal and vertical padding inside controls.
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

/// How far surfaces are from the background, and a pressed control from its
/// surface, on each channel.
const SURFACE: i32 = 0x0E;
const ACTIVE: i32 = 0x32;

/// The least contrast for text, and for hints and anything else that may be
/// fainter: WCAG's 4.5 and 3.
pub(crate) const READABLE: f32 = 4.5;
const VISIBLE: f32 = 3.0;

impl Theme {
    /// Light text on dark gray.
    pub fn dark() -> Self {
        Self::from_background(Color::rgb(0x1D, 0x1D, 0x1D))
    }

    /// Dark text on light gray.
    pub fn light() -> Self {
        Self::from_background(Color::rgb(0xF0, 0xF0, 0xF0))
    }

    /// A theme derived from the window's background color. Text is near-white
    /// or near-black, whichever has the higher contrast with the background,
    /// or pure white or black if that contrast is below 4.5. Surfaces are
    /// lighter than a dark background and darker than a light one. Near
    /// mid-gray this is reversed if text on a pressed control would otherwise
    /// have a contrast below 4.5.
    pub fn from_background(background: Color) -> Self {
        let near_white = Color::rgb(0xE6, 0xE6, 0xE6);
        let near_black = Color::rgb(0x1E, 0x1E, 0x1E);
        let dark = contrast(near_white, background) >= contrast(near_black, background);
        let (near, pure) = if dark {
            (near_white, Color::WHITE)
        } else {
            (near_black, Color::BLACK)
        };
        let text = if contrast(near, background) >= READABLE {
            near
        } else {
            pure
        };
        let towards = if dark { 1 } else { -1 };
        // A pressed control is the farthest from the background.
        let farthest = shift(background, (SURFACE + ACTIVE) * towards);
        let step = if contrast(text, farthest) >= READABLE {
            towards
        } else {
            -towards
        };
        let surface = shift(background, SURFACE * step);
        let field = shift(surface, -0x08 * step);
        let field = if contrast(text, field) >= READABLE {
            field
        } else {
            background
        };
        let warning = if dark {
            Color::rgb(0xE0, 0xA0, 0x40)
        } else {
            Color::rgb(0x9A, 0x60, 0x00)
        };
        let error = if dark {
            Color::rgb(0xE8, 0x7C, 0x6A)
        } else {
            Color::rgb(0xB0, 0x30, 0x20)
        };
        Self {
            background,
            surface,
            border: shift(surface, 0x18 * step),
            control: shift(surface, 0x14 * step),
            control_hover: shift(surface, 0x24 * step),
            control_active: shift(surface, ACTIVE * step),
            field,
            text,
            text_weak: legible(mix(text, surface, 0.45), text, surface, VISIBLE),
            accent: ACCENT,
            on_accent: Color::WHITE,
            warning: legible(warning, text, surface, VISIBLE),
            error: legible(error, text, surface, VISIBLE),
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

    /// This theme with another accent color. Sets `on_accent` to white or black
    /// depending on the accent's luminance.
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
        luminance(self.text) > luminance(self.background)
    }

    /// The background color of a control in the given state.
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

    /// The label color of a control in the given state.
    pub fn control_text(&self, state: State) -> Color {
        if !state.enabled {
            return self.text_weak;
        }
        // The accent tints a selected control, and may be any color.
        let fill = self.control_fill(state);
        if !state.selected || contrast(self.text, fill) >= READABLE {
            self.text
        } else if contrast(Color::WHITE, fill) >= contrast(Color::BLACK, fill) {
            Color::WHITE
        } else {
            Color::BLACK
        }
    }

    /// The accent, dimmed for a control that is on but disabled.
    pub(crate) fn accent_fill(&self, enabled: bool) -> Color {
        if enabled {
            self.accent
        } else {
            mix(self.accent, self.surface, 0.6)
        }
    }

    /// A mark on [`accent_fill`](Self::accent_fill).
    pub(crate) fn accent_mark(&self, enabled: bool) -> Color {
        if enabled {
            self.on_accent
        } else {
            self.text_weak
        }
    }
}

/// The theme `ui`'s context holds now.
pub(crate) fn of<C: KitContext, S>(ui: &Ui<'_, C, S>) -> Theme {
    *ui.context().theme()
}

/// Build `content` in `ui` using `theme`, then restore the previous theme.
pub fn with_theme<C: KitContext, S, R>(
    ui: &mut Ui<'_, C, S>,
    theme: Theme,
    content: impl FnOnce(&mut Ui<'_, C, S>) -> R,
) -> R {
    let outer = mem::replace(ui.context_mut().theme_mut(), theme);
    let result = content(ui);
    *ui.context_mut().theme_mut() = outer;
    result
}

/// Adds a theme to a blit context, making it a [`KitContext`]. Everything else
/// is forwarded to `context`.
///
/// With `blit-desktop`, use `Themed<DesktopContext<G>>` as the application's
/// context.
#[derive(Clone, Copy, Debug, Default)]
pub struct Themed<C> {
    pub context: C,
    pub theme: Theme,
}

impl<C> Themed<C> {
    pub fn new(context: C, theme: Theme) -> Self {
        Self { context, theme }
    }
}

impl<C> KitContext for Themed<C>
where
    Self: crate::Draw,
{
    fn theme(&self) -> &Theme {
        &self.theme
    }

    fn theme_mut(&mut self) -> &mut Theme {
        &mut self.theme
    }
}

impl<C: blit::Context> blit::Context for Themed<C> {
    type Scalar = C::Scalar;

    fn duplicate_key(&mut self, scope: Scope, key: u64, location: &'static Location<'static>) {
        self.context.duplicate_key(scope, key, location);
    }
}

impl<C: HasFrameStore> HasFrameStore for Themed<C> {
    fn store(&self) -> &FrameStore {
        self.context.store()
    }

    fn store_mut(&mut self) -> FrameStoreMut<'_> {
        self.context.store_mut()
    }
}

impl<C: blit_gui::Context> blit_gui::Context for Themed<C> {
    fn text(&mut self) -> &mut dyn TextSystem {
        self.context.text()
    }
}

impl<C: blit_widget::Context> blit_widget::Context for Themed<C> {
    const SLOP: Self::Scalar = C::SLOP;
    const MOUSE_SLOP: Self::Scalar = C::MOUSE_SLOP;
}

impl<C: blit_widget::Clipboard> blit_widget::Clipboard for Themed<C> {
    fn copy(&mut self, text: &str) {
        self.context.copy(text);
    }

    fn request_paste(&mut self) {
        self.context.request_paste();
    }

    fn paste(&self) -> Option<&str> {
        self.context.paste()
    }
}

impl<C: Paint<T>, T> Paint<T> for Themed<C> {
    fn paint(&mut self, area: Rect<C::Scalar>, command: &T) {
        self.context.paint(area, command);
    }
}

/// `blit-desktop` reaches its own context this way.
impl<C: AsMut<T>, T> AsMut<T> for Themed<C> {
    fn as_mut(&mut self) -> &mut T {
        self.context.as_mut()
    }
}

/// The state of a control, which determines its colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
    /// Whether the control is selected or switched on.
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

/// The approximate brightness of `color`, from 0 to 1, using Rec. 601 weights
/// without gamma correction.
pub fn luminance(color: Color) -> f32 {
    (0.299 * f32::from(color.red) + 0.587 * f32::from(color.green) + 0.114 * f32::from(color.blue))
        / 255.0
}

/// The WCAG contrast ratio of two opaque colors, from 1 to 21.
pub(crate) fn contrast(a: Color, b: Color) -> f32 {
    let (a, b) = (relative_luminance(a), relative_luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The light `color` gives off, from 0 to 1.
fn relative_luminance(color: Color) -> f32 {
    // sRGB to linear, by a cubic that stays close to the real curve: `core`
    // has no `powf`.
    let linear = |channel: u8| {
        let c = f32::from(channel) / 255.0;
        c * (c * (c * 0.305_306 + 0.682_171_1) + 0.012_522_9)
    };
    0.2126 * linear(color.red) + 0.7152 * linear(color.green) + 0.0722 * linear(color.blue)
}

/// `color`, moved towards `text` only as far as it takes to reach a contrast
/// of `least` on `fill`.
pub(crate) fn legible(color: Color, text: Color, fill: Color, least: f32) -> Color {
    (0..10)
        .map(|tenths| mix(color, text, tenths as f32 / 10.0))
        .find(|&mixed| contrast(mixed, fill) >= least)
        .unwrap_or(text)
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

    #[test]
    fn contrast_matches_known_ratios() {
        assert!((contrast(Color::WHITE, Color::BLACK) - 21.0).abs() < 0.1);
        // The gray WCAG checkers give as 4.54 on white.
        let gray = contrast(Color::rgb(0x76, 0x76, 0x76), Color::WHITE);
        assert!((gray - 4.54).abs() < 0.1, "{gray}");
    }

    #[test]
    fn the_stock_themes_keep_their_colors() {
        let dark = Theme::dark();
        assert_eq!(dark.text, Color::rgb(0xE6, 0xE6, 0xE6));
        assert_eq!(dark.surface, Color::rgb(0x2B, 0x2B, 0x2B));
        assert_eq!(dark.text_weak, mix(dark.text, dark.surface, 0.45));
        assert_eq!(dark.warning, Color::rgb(0xE0, 0xA0, 0x40));
        let light = Theme::light();
        assert_eq!(light.text, Color::rgb(0x1E, 0x1E, 0x1E));
        assert_eq!(light.surface, Color::rgb(0xE2, 0xE2, 0xE2));
        assert_eq!(light.text_weak, mix(light.text, light.surface, 0.45));
        assert_eq!(light.error, Color::rgb(0xB0, 0x30, 0x20));
    }

    /// Every sixteenth level of each channel, and the last.
    fn colors() -> impl Iterator<Item = Color> {
        let levels = || (0..=16).map(|i| (i * 16).min(255) as u8);
        levels().flat_map(move |r| {
            levels().flat_map(move |g| levels().map(move |b| Color::rgb(r, g, b)))
        })
    }

    #[test]
    fn text_reads_on_any_background() {
        for background in colors() {
            let theme = Theme::from_background(background);
            for fill in [
                theme.background,
                theme.surface,
                theme.field,
                theme.control,
                theme.control_hover,
                theme.control_active,
            ] {
                let ratio = contrast(theme.text, fill);
                assert!(ratio >= READABLE, "{background:?} {fill:?}: {ratio}");
            }
            assert!(contrast(theme.text_weak, theme.surface) >= VISIBLE);
        }
    }

    #[test]
    fn a_selected_label_reads_on_any_accent() {
        let selected = State::default().selected(true);
        for base in [Theme::dark(), Theme::light()] {
            for accent in colors() {
                let theme = base.with_accent(accent);
                let ratio = contrast(theme.control_text(selected), theme.control_fill(selected));
                assert!(ratio >= READABLE, "{accent:?}: {ratio}");
            }
        }
    }

    #[test]
    fn a_disabled_control_that_is_on_is_dimmed() {
        for theme in [Theme::dark(), Theme::light()] {
            assert_eq!(theme.accent_fill(true), theme.accent);
            assert_ne!(theme.accent_fill(false), theme.accent);
            assert_eq!(theme.accent_mark(false), theme.text_weak);
        }
    }
}
