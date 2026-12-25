//! A line of text to type in.

use blit::{Constraints, Fit, Sides, Size, Ui, Widget};
use blit_gui::color::Color;
use blit_gui::text::{FrameText, TextOptions, TextOverflow, TextWrap, VerticalAlign};
use blit_gui_widget::text_input::{TextInput, TextInputResponse};
use blit_widget::layout::{Align, flex};

use crate::paint::style;
use crate::{KitContext, paint, theme};

/// The text being edited, its cursor and its undo history: `blit-gui-widget`'s
/// text input state, kept by the caller between frames. Read it with
/// `value()` and set it with `set_value`.
pub type TextFieldState = blit_gui_widget::text_input::TextInputState;

blit::builder! {
    /// `blit-gui-widget`'s text input in a framed field that lights up while
    /// it has focus. Returns the text input's response; `changed` is set on
    /// the frame the text changes.
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/text-field.md")]
    pub struct TextField<'a> {
        new(state: &'a mut TextFieldState),
        /// Shown, weak, while the field is empty.
        placeholder: &'a str = "",
        width: f32 = 200.0,
        /// Wrap and take Enter as a new line.
        multiline: bool = false,
        /// Drawn dim, and takes no focus, typing or selection.
        enabled: bool = true,
    }
}

impl<C> Widget<C> for TextField<'_>
where
    C: KitContext + blit_widget::Clipboard,
{
    type Response = TextInputResponse;

    fn build(self, ui: Ui<'_, C>) -> TextInputResponse {
        let theme = &theme::of(&ui);
        let focused = self.enabled && ui.focus_within().is_some();
        let limits = Constraints {
            min: Size::new(self.width, theme.control_height),
            max: Size::new(self.width, f32::INFINITY),
        };
        let mut field = ui
            .constrain(limits)
            .layout(flex::row().align(Align::Stretch));
        let outline = if focused { theme.accent } else { theme.border };
        field.insert(paint::frame(
            if self.enabled {
                theme.field
            } else {
                theme.surface
            },
            outline,
            theme.border_width,
            theme.radius,
        ));
        // Inside the input, so a click on the field's edge lands in it.
        let padding = Sides::xy(theme.padding_y + 2.0, theme.padding_y);
        if !self.enabled {
            // Plain text in place of the input, which also drops its focus.
            let value = self.state.value();
            let text = if value.is_empty() {
                self.placeholder
            } else {
                value
            };
            let options = if self.multiline {
                TextOptions::new().wrap(TextWrap::Word)
            } else {
                TextOptions::new()
                    .max_lines(1)
                    .overflow(TextOverflow::Ellipsis)
                    .vertical_align(VerticalAlign::Center)
            };
            let mut body = field.child().item(flex::item().grow());
            let color = theme.text_weak;
            let run = body
                .context_mut()
                .text()
                .text_run(text, style(theme.text_size, color));
            let multiline = self.multiline;
            // Sized as the input sizes itself, so nothing moves when the
            // field is enabled or disabled.
            body.measure(move |cx, constraints: Constraints<f32>| {
                let pad = padding.size();
                let width = constraints.max.width;
                let wrap = (multiline && width.is_finite()).then(|| (width - pad.width).max(0.0));
                let mut fit = cx.text().measure(run, wrap, options);
                fit.min.width = 0.0;
                if multiline {
                    fit.min.height = 0.0;
                }
                Fit::new(fit.min + pad, fit.natural + pad)
            });
            body.paint(move |cx, area| {
                let context = cx.context_mut();
                let colors = context.store_mut().slice_from(&[color]);
                let text = FrameText::new(run, colors).options(options);
                context.paint(area.inset(padding), &text);
            });
            return TextInputResponse::default();
        }
        let selection = Color {
            alpha: 140,
            ..theme.accent
        };
        field.child().item(flex::item().grow()).build(
            TextInput::new(self.state)
                .multiline(self.multiline)
                .padding(padding)
                .style(style(theme.text_size, theme.text))
                .placeholder(self.placeholder)
                .placeholder_color(theme.text_weak)
                .cursor_background(theme.text)
                .selection_background(selection),
        )
    }
}
