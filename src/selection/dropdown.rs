//! One choice of several, from a list that drops down.

use blit::{Sides, Ui, Widget};
use blit_widget::interact;
use blit_widget::layout::{Align, flex};
use blit_widget::popover::{Popover, PopoverState};

use crate::paint::Arrow;
use crate::theme::{State, mix};
use crate::{KitContext, ScrollPanel, ScrollState, Theme, paint, theme};

/// Space between the list's edge and its options.
const INSET: f32 = 3.0;

/// Whether a [`Dropdown`]'s list is open and how far it is scrolled, kept by the caller between frames.
#[derive(Debug, Default)]
pub struct DropdownState {
    pub popover: PopoverState,
    pub scroll: ScrollState,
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
    #[doc = ""]
    #[doc = include_str!("../../docs/widgets/dropdown.md")]
    pub struct Dropdown<'a> {
        new(state: &'a mut DropdownState, options: &'a [&'a str], selected: &'a mut usize),
        width: f32 = 160.0,
        /// The tallest the list gets before it scrolls. It is never taller
        /// than the window.
        max_height: f32 = 240.0,
        /// Drawn dim, and never opened. Closes the list if it is open.
        enabled: bool = true,
    }
}

impl<C: KitContext> Widget<C> for Dropdown<'_> {
    type Response = bool;

    fn build(self, ui: Ui<'_, C>) -> bool {
        let theme = &theme::of(&ui);
        let Self {
            state,
            options,
            selected,
            width,
            max_height,
            enabled,
        } = self;
        let current = *selected;
        let label = options.get(current).copied().unwrap_or("");
        if !enabled {
            state.popover.open = false;
            let disabled = State {
                enabled: false,
                ..State::default()
            };
            trigger(ui, theme, label, width, disabled);
            return false;
        }
        let mut picked = None;
        let row_height = theme.control_height - 2.0;
        let rows = row_height * options.len() as f32;
        let height = (rows + INSET * 2.0).min(max_height).min(ui.screen().height);
        let DropdownState { popover, scroll } = state;
        if !popover.open {
            // Open with the current option in the middle, or as near as the
            // ends of the list allow.
            let view = height - INSET * 2.0;
            let middle = row_height * (current as f32 + 0.5) - view / 2.0;
            scroll.jump_to(middle.min(rows - view).max(0.0));
        }
        Popover::new(popover)
            .y(2.0)
            .begin(ui)
            .trigger(|ui, press, open| {
                let state = State::of(&press, true).selected(open);
                trigger(ui, theme, label, width, state);
            })
            .content(|ui| {
                let mut list = ui
                    .constrain(paint::exactly(width, height))
                    .layout(flex::column().align(Align::Stretch))
                    .pad(Sides::all(INSET));
                list.insert(paint::frame(
                    theme.surface,
                    theme.border,
                    theme.border_width,
                    theme.radius,
                ));
                let view = list.child().item(flex::item().grow());
                ScrollPanel::new(scroll).show(view, |ui| {
                    let mut list = ui.layout(flex::column().align(Align::Stretch));
                    for (index, option) in options.iter().enumerate() {
                        let mut item = list.child();
                        let press = item.interact(interact::press());
                        if press.clicked {
                            picked = Some(index);
                        }
                        let mut row = item
                            .constrain(paint::exactly(width - INSET * 2.0, row_height))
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

/// The button with the option chosen, in `state`, which is selected while
/// the list is open.
fn trigger<C: KitContext>(ui: Ui<'_, C>, theme: &Theme, label: &str, width: f32, state: State) {
    let mut row = ui
        .constrain(paint::exactly(width, theme.control_height))
        .layout(flex::row().gap(theme.gap).align(Align::Center))
        .pad(Sides::xy(theme.padding_y + 4.0, 0.0));
    let outline = if state.selected {
        theme.accent
    } else {
        theme.border
    };
    // Open, it is lit by its outline alone.
    let fill = theme.control_fill(State {
        pressed: false,
        selected: false,
        ..state
    });
    row.insert(paint::frame(
        fill,
        outline,
        theme.border_width,
        theme.radius,
    ));
    {
        // Takes what the arrow leaves, so a long option is cut short rather
        // than pushing the arrow out.
        let mut text = row
            .child()
            .item(flex::item().grow())
            .layout(flex::row().align(Align::Center));
        let color = if state.enabled {
            theme.text
        } else {
            theme.text_weak
        };
        paint::line(&mut text, label, theme.text_size, color);
    }
    paint::arrow(&mut row, Arrow::Down, theme.small_size, theme.text_weak);
}
