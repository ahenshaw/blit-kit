//! One choice of several, from a list that drops down.

use blit::{Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, flex};
use blit_widget::popover::{Popover, PopoverState};

use crate::paint::Arrow;
use crate::theme::{State, mix};
use crate::{KitContext, Theme, paint};

/// Whether a [`Dropdown`]'s list is open, kept by the caller between frames.
#[derive(Debug, Default)]
pub struct DropdownState {
    pub popover: PopoverState,
}

impl DropdownState {
    pub fn is_open(&self) -> bool {
        self.popover.open
    }
}

blit::builder! {
    /// A button showing `options[selected]` that drops down the list of
    /// options; picking one sets `selected` and closes the list, as does a
    /// click anywhere else. Uses `blit-widget`'s popover. Returns whether
    /// `selected` changed.
    pub struct Dropdown<'a> {
        new(theme: &'a Theme, state: &'a mut DropdownState, options: &'a [&'a str], selected: &'a mut usize),
        width: f32 = 160.0,
    }
}

impl<C: KitContext> Widget<C> for Dropdown<'_> {
    type Response = bool;

    fn build(self, ui: Ui<'_, C>) -> bool {
        let Self {
            theme,
            state,
            options,
            selected,
            width,
        } = self;
        let current = *selected;
        let label = options.get(current).copied().unwrap_or("");
        let mut picked = None;
        Popover::new(&mut state.popover)
            .y(2.0)
            .begin(ui)
            .trigger(|ui, press, open| {
                let state = State::of(&press, true).selected(open);
                let mut row = ui
                    .constrain(paint::exactly(width, theme.control_height))
                    .layout(flex::row().gap(theme.gap).align(Align::Center))
                    .pad(Sides::xy(theme.padding_y + 4.0, 0.0));
                let outline = if open { theme.accent } else { theme.border };
                let fill = if state.hovered {
                    theme.control_hover
                } else {
                    theme.control
                };
                row.insert(paint::frame(
                    fill,
                    outline,
                    theme.border_width,
                    theme.radius,
                ));
                {
                    // Takes what the arrow leaves, so a long option is cut
                    // short rather than pushing the arrow out.
                    let mut text = row
                        .child()
                        .item(flex::item().grow())
                        .layout(flex::row().align(Align::Center));
                    paint::line(&mut text, label, theme.text_size, theme.text);
                }
                paint::arrow(&mut row, Arrow::Down, theme.small_size, theme.text_weak);
            })
            .content(|ui| {
                let mut list = ui
                    .layout(flex::column().align(Align::Stretch))
                    .pad(Sides::all(3.0));
                list.insert(paint::frame(
                    theme.surface,
                    theme.border,
                    theme.border_width,
                    theme.radius,
                ));
                for (index, option) in options.iter().enumerate() {
                    let mut item = list.child();
                    let press = item.interact(interact::press());
                    if press.clicked {
                        picked = Some(index);
                    }
                    let mut row = item
                        .constrain(paint::exactly(width - 6.0, theme.control_height - 2.0))
                        .layout(flex::row().align(Align::Center))
                        .pad(Sides::xy(theme.padding_y + 4.0, 0.0));
                    let chosen = index == current;
                    if press.hovered {
                        row.insert(paint::frame(theme.accent, theme.accent, 0.0, theme.radius));
                    } else if chosen {
                        let tint = mix(theme.surface, theme.accent, 0.3);
                        row.insert(paint::frame(tint, tint, 0.0, theme.radius));
                    }
                    let color = if press.hovered {
                        theme.on_accent
                    } else {
                        theme.text
                    };
                    paint::line(&mut row, option, theme.text_size, color);
                }
            });
        let Some(index) = picked else {
            return false;
        };
        state.popover.open = false;
        let changed = index != *selected;
        *selected = index;
        changed
    }
}
