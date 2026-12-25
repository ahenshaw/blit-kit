#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;

use blit::Paint;
use blit_gui::path::FramePath;
use blit_gui::rectangle::FrameRectangle;
use blit_gui::text::FrameText;

pub use blit;
pub use blit_gui;
pub use blit_widget;

pub mod theme;
pub use theme::{State, Theme, Themed, with_theme};

/// Labels, separators and progress bars.
pub mod display {
    pub mod label;
    pub mod progress;
    pub mod separator;
}
pub use display::label::{Label, TextSize};
pub use display::progress::ProgressBar;
pub use display::separator::Separator;

/// Buttons, links, checkboxes, radio buttons, switches, sliders and drag
/// values.
pub mod controls {
    pub mod button;
    pub mod checkbox;
    pub mod drag_value;
    pub mod link;
    pub mod radio;
    pub mod slider;
    pub mod switch;
}
pub use controls::button::{Button, ButtonVariant};
pub use controls::checkbox::Checkbox;
pub use controls::drag_value::DragValue;
pub use controls::link::Link;
pub use controls::radio::Radio;
pub use controls::slider::Slider;
pub use controls::switch::Switch;

/// Panels, collapsing sections, scroll panels and spacing.
pub mod containers {
    pub mod collapsing;
    pub mod panel;
    #[cfg(feature = "stateful")]
    pub mod scroll_panel;
    pub mod space;
}
pub use containers::collapsing::Collapsing;
pub use containers::panel::Panel;
#[cfg(feature = "stateful")]
pub use containers::scroll_panel::{ScrollPanel, ScrollState};
pub use containers::space::{space, spring};

/// Dropdowns.
#[cfg(feature = "stateful")]
pub mod selection {
    pub mod dropdown;
}
#[cfg(feature = "stateful")]
pub use selection::dropdown::{Dropdown, DropdownState};

/// Text fields.
#[cfg(feature = "text-field")]
pub mod input {
    pub mod text_field;
}
#[cfg(feature = "text-field")]
pub use input::text_field::{TextField, TextFieldState};

/// A context that can draw rectangles, paths and text, and has the settings
/// `blit-widget` needs. Contexts from `blit-desktop` implement it.
pub trait Draw:
    blit_gui::Context
    + blit_widget::Context
    + Paint<FrameRectangle>
    + Paint<FramePath>
    + Paint<FrameText>
{
}

impl<C> Draw for C where
    C: blit_gui::Context
        + blit_widget::Context
        + Paint<FrameRectangle>
        + Paint<FramePath>
        + Paint<FrameText>
{
}

/// A blit context that can [`Draw`] and has a [`Theme`]. Wrap a context in
/// [`Themed`], or implement this trait for your own context type.
pub trait KitContext: Draw {
    /// The current theme. Widgets read it when they are built.
    fn theme(&self) -> &Theme;

    /// Mutable access to the theme. Changes apply to widgets built afterwards.
    fn theme_mut(&mut self) -> &mut Theme;
}

/// A row or column from `blit-widget`'s flex layout.
pub type Flex<'a, C> = blit::Ui<'a, C, blit::state::Open<blit_widget::layout::flex::Layout<f32>>>;

pub(crate) mod paint;

#[cfg(test)]
pub(crate) mod testing;

#[cfg(test)]
mod tests;
