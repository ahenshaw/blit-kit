//! A line of text to type in.

use blit::{Constraints, Sides, Size, Ui, Widget};
use blit_gui::color::Color;
use blit_gui_widget::text_input::{TextInput, TextInputResponse};
use blit_widget::layout::{Align, flex};

use crate::paint::style;
use crate::{KitContext, Theme, paint};

/// The text being edited, its cursor and its undo history: `blit-gui-widget`'s
/// text input state, kept by the caller between frames. Read it with
/// `value()` and set it with `set_value`.
pub type TextFieldState = blit_gui_widget::text_input::TextInputState;

blit::builder! {
    /// `blit-gui-widget`'s text input in a framed field that lights up while
    /// it has focus. Returns the text input's response; `changed` is set on
    /// the frame the text changes.
    pub struct TextField<'a> {
        new(theme: &'a Theme, state: &'a mut TextFieldState),
        /// Shown, weak, while the field is empty.
        placeholder: &'a str = "",
        width: f32 = 200.0,
        /// Wrap and take Enter as a new line.
        multiline: bool = false,
    }
}

impl<C> Widget<C> for TextField<'_>
where
    C: KitContext + blit_widget::Clipboard,
{
    type Response = TextInputResponse;

    fn build(self, ui: Ui<'_, C>) -> TextInputResponse {
        let theme = self.theme;
        let focused = ui.focus_within().is_some();
        let limits = Constraints {
            min: Size::new(self.width, theme.control_height),
            max: Size::new(self.width, f32::INFINITY),
        };
        let mut field = ui
            .constrain(limits)
            .layout(flex::row().align(Align::Stretch));
        let outline = if focused { theme.accent } else { theme.border };
        field.insert(paint::frame(
            theme.field,
            outline,
            theme.border_width,
            theme.radius,
        ));
        let selection = Color {
            alpha: 140,
            ..theme.accent
        };
        field.child().item(flex::item().grow()).build(
            TextInput::new(self.state)
                .multiline(self.multiline)
                // Inside the input, so a click on the field's edge lands in it.
                .padding(Sides::xy(theme.padding_y + 2.0, theme.padding_y))
                .style(style(theme.text_size, theme.text))
                .placeholder(self.placeholder)
                .placeholder_color(theme.text_weak)
                .cursor_background(theme.text)
                .selection_background(selection),
        )
    }
}
