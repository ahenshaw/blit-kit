//! Text.

use blit::{Ui, Widget};
use blit_gui::color::Color;
use blit_gui::text::{Text, TextOptions, TextOverflow, TextWrap, VerticalAlign};

use crate::paint::style;
use crate::{KitContext, Theme, theme};

/// Which of the theme's text sizes a label uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextSize {
    Small,
    #[default]
    Body,
    Heading,
}

impl TextSize {
    pub fn of(self, theme: &Theme) -> f32 {
        match self {
            Self::Small => theme.small_size,
            Self::Body => theme.text_size,
            Self::Heading => theme.heading_size,
        }
    }
}

blit::builder! {
    /// Text in the theme's colors. One line, cut short with an ellipsis,
    /// unless it [wraps](Self::wrap).
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/label.md")]
    pub struct Label<'a> {
        new(text: &'a str),
        size: TextSize = TextSize::Body,
        /// In the theme's weak color, for hints and captions.
        weak: bool = false,
        /// A color of its own, in place of the theme's.
        #[into]
        color: Option<Color> = None,
        /// Wrap at word boundaries to the width given.
        wrap: bool = false,
    }
}

impl<'a> Label<'a> {
    /// A label in the heading size.
    pub fn heading(text: &'a str) -> Self {
        Self::new(text).size(TextSize::Heading)
    }

    /// A label in the small size and the weak color.
    pub fn caption(text: &'a str) -> Self {
        Self::new(text).size(TextSize::Small).weak(true)
    }
}

impl<C: KitContext> Widget<C> for Label<'_> {
    type Response = ();

    fn build(self, mut ui: Ui<'_, C>) {
        let theme = &theme::of(&ui);
        let color = self.color.unwrap_or(if self.weak {
            theme.text_weak
        } else {
            theme.text
        });
        let options = if self.wrap {
            TextOptions::new().wrap(TextWrap::Word)
        } else {
            TextOptions::new()
                .max_lines(1)
                .overflow(TextOverflow::Ellipsis)
                .vertical_align(VerticalAlign::Center)
        };
        ui.insert(
            Text::new(self.text)
                .style(style(self.size.of(theme), color))
                .options(options),
        );
    }
}
