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

/// Text: labels, headings, separators, progress.
pub mod display {
    pub mod label;
    pub mod progress;
    pub mod separator;
}
pub use display::label::{Label, TextSize};
pub use display::progress::ProgressBar;
pub use display::separator::Separator;

/// Things to press and drag: buttons, links, checkboxes, radios, switches,
/// sliders.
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

/// Laying things out: gaps, springs, panels, collapsing sections and
/// scrolling.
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

/// Choosing one of several.
#[cfg(feature = "stateful")]
pub mod selection {
    pub mod dropdown;
}
#[cfg(feature = "stateful")]
pub use selection::dropdown::{Dropdown, DropdownState};

/// Typing.
#[cfg(feature = "text-field")]
pub mod input {
    pub mod text_field;
}
#[cfg(feature = "text-field")]
pub use input::text_field::{TextField, TextFieldState};

/// What the kit draws with: rectangles, paths and text, and the tuning
/// `blit-widget`'s interactions read. Every context from `blit-desktop`
/// qualifies, with either renderer.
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

/// A blit context the kit's widgets can be built in: one that can [`Draw`],
/// and holds the [`Theme`] to draw with. Wrap a context in [`Themed`] to make
/// it one, or implement this for a context of your own.
pub trait KitContext: Draw {
    /// The theme widgets draw with, read as each is built.
    fn theme(&self) -> &Theme;

    /// The theme, to change it for whatever is built next.
    fn theme_mut(&mut self) -> &mut Theme;
}

/// A row or column being filled, as `blit-widget`'s flex layout gives it.
pub type Flex<'a, C> = blit::Ui<'a, C, blit::state::Open<blit_widget::layout::flex::Layout<f32>>>;

pub(crate) mod paint;

#[cfg(test)]
pub(crate) mod testing;

#[cfg(test)]
mod tests;
