//! Each widget, driven through a real blit frame with synthetic input.
//!
//! Every frame is built in a column at the window's top-left, so a widget's
//! first pixels are near (0, 0).

extern crate std;

use blit::Ui;
use blit::input::{Input, TouchPhase};
use blit_widget::layout::{Align, flex};

#[cfg(feature = "stateful")]
use crate::testing::wheel;
use crate::testing::{Context, Harness, down, moved, touch, up};
use crate::*;

/// `build` in a column at the top-left, as a window would hold it.
fn column<R>(ui: Ui<'_, Context>, build: impl FnOnce(&mut Flex<'_, Context>) -> R) -> R {
    let mut column = ui.layout(flex::column().align(Align::Start));
    build(&mut column)
}

#[test]
fn a_button_is_clicked_by_a_press_and_release_on_it() {
    let mut h = Harness::new();
    let [_, pressed, released] = h.click(10.0, 10.0, |ui| {
        column(ui, |c| c.child().build(Button::new("Save")))
    });
    assert!(pressed.active && !pressed.clicked);
    assert!(released.clicked);
}

#[test]
fn a_click_elsewhere_or_on_a_disabled_button_does_nothing() {
    let mut h = Harness::new();
    let [_, _, missed] = h.click(300.0, 250.0, |ui| {
        column(ui, |c| c.child().build(Button::new("Save")))
    });
    assert!(!missed.clicked);
    let mut h = Harness::new();
    let [_, _, disabled] = h.click(10.0, 10.0, |ui| {
        column(ui, |c| c.child().build(Button::new("Save").enabled(false)))
    });
    assert!(!disabled.clicked && !disabled.hovered);
}

#[test]
fn a_checkbox_and_a_switch_flip_their_value() {
    let mut on = false;
    let mut h = Harness::new();
    let [_, _, flipped] = h.click(5.0, 10.0, |ui| {
        column(ui, |c| c.child().build(Checkbox::new(&mut on, "Grid")))
    });
    assert!(flipped);
    assert!(on);

    let mut h = Harness::new();
    h.click(5.0, 10.0, |ui| {
        column(ui, |c| c.child().build(Switch::new(&mut on)))
    });
    assert!(!on);
}

#[test]
fn radios_over_one_value_choose_between_them() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Shape {
        Circle,
        Square,
    }
    let theme = Theme::dark();
    let mut shape = Shape::Circle;
    let mut h = Harness::new();
    // Two rows; the second starts below the first, which is a line and its
    // padding tall.
    let y = theme.text_size + theme.padding_y * 2.0 + 6.0;
    let [_, _, changed] = h.click(5.0, y, |ui| {
        column(ui, |c| {
            let a = c
                .child()
                .build(Radio::new(&mut shape, Shape::Circle, "Circle"));
            let b = c
                .child()
                .build(Radio::new(&mut shape, Shape::Square, "Square"));
            (a, b)
        })
    });
    assert_eq!(changed, (false, true));
    assert_eq!(shape, Shape::Square);

    // Clicking the one already chosen changes nothing.
    let [_, _, again] = h.click(5.0, y, |ui| {
        column(ui, |c| {
            c.child()
                .build(Radio::new(&mut shape, Shape::Circle, "Circle"));
            c.child()
                .build(Radio::new(&mut shape, Shape::Square, "Square"))
        })
    });
    assert!(!again);
}

#[test]
fn a_slider_jumps_to_a_press_and_follows_a_drag_past_its_ends() {
    let theme = Theme::dark();
    let mut value = 0.0;
    let mut h = Harness::new();
    let width = 110.0;
    let build = |ui: Ui<'_, Context>, value: &mut f32| {
        column(ui, |c| {
            c.child().build(Slider::new(value, 0.0, 1.0).width(width))
        })
    };
    h.frame(Input::None, |ui| build(ui, &mut value));
    // The knob's center travels from knob/2 to width - knob/2.
    let knob = theme.text_size;
    let middle = knob / 2.0 + (width - knob) / 2.0;
    assert!(h.frame(down(middle, 10.0), |ui| build(ui, &mut value)));
    assert!((value - 0.5).abs() < 0.01, "{value}");
    h.frame(moved(1000.0, 10.0), |ui| build(ui, &mut value));
    assert_eq!(value, 1.0, "dragged off the end it stops at the top");
    h.frame(up(1000.0, 10.0), |ui| build(ui, &mut value));
    // Moving after letting go changes nothing.
    assert!(!h.frame(moved(0.0, 10.0), |ui| build(ui, &mut value)));
    assert_eq!(value, 1.0);
}

#[test]
fn a_drag_value_changes_by_speed_a_pixel() {
    let mut value = 10.0;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, value: &mut f64| {
        column(ui, |c| c.child().build(DragValue::new(value).speed(0.5)))
    };
    h.frame(Input::None, |ui| build(ui, &mut value));
    h.frame(down(20.0, 10.0), |ui| build(ui, &mut value));
    h.frame(moved(30.0, 10.0), |ui| build(ui, &mut value));
    h.frame(moved(60.0, 10.0), |ui| build(ui, &mut value));
    h.frame(up(60.0, 10.0), |ui| build(ui, &mut value));
    assert_eq!(value, 30.0, "40 pixels at a half each");
}

#[test]
fn a_collapsing_section_shows_its_body_only_while_open() {
    let mut open = false;
    let mut h = Harness::new();
    let [shut, _, opened] = h.click(5.0, 8.0, |ui| {
        Collapsing::new("More", &mut open).show(ui, |body| {
            body.child().build(Label::new("inside"));
        })
    });
    assert!(shut.is_none());
    assert!(opened.is_some());
    assert!(open);
}

#[cfg(feature = "stateful")]
#[test]
fn a_dropdown_opens_on_a_click_and_a_pick_closes_it() {
    let theme = Theme::dark();
    let options = ["Auto", "Always", "Never"];
    let mut state = DropdownState::default();
    let mut selected = 0;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, state: &mut DropdownState, selected: &mut usize| {
        column(ui, |c| {
            c.child().build(Dropdown::new(state, &options, selected))
        })
    };
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected));
    assert!(state.is_open());

    // The list opens below the button, a row per option.
    let row = theme.control_height - 2.0;
    let third = theme.control_height + 2.0 + 3.0 + row * 2.5;
    let [_, _, changed] = h.click(20.0, third, |ui| build(ui, &mut state, &mut selected));
    assert!(changed);
    assert_eq!(selected, 2);
    assert!(!state.is_open());
}

#[cfg(feature = "stateful")]
#[test]
fn a_click_outside_an_open_dropdown_closes_it_without_a_pick() {
    let options = ["Auto", "Always"];
    let mut state = DropdownState::default();
    let mut selected = 1;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, state: &mut DropdownState, selected: &mut usize| {
        column(ui, |c| {
            c.child().build(Dropdown::new(state, &options, selected))
        })
    };
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected));
    assert!(state.is_open());
    h.click(390.0, 290.0, |ui| build(ui, &mut state, &mut selected));
    assert!(!state.is_open());
    assert_eq!(selected, 1);
}

#[cfg(feature = "text-field")]
#[test]
fn a_text_field_takes_typing_once_clicked() {
    let mut state = TextFieldState::default();
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, state: &mut TextFieldState| {
        column(ui, |c| {
            c.child().build(TextField::new(state).placeholder("name"))
        })
    };
    h.click(20.0, 10.0, |ui| build(ui, &mut state));
    let typed = h.frame(Input::Text("hello".into()), |ui| build(ui, &mut state));
    assert!(typed.changed);
    assert_eq!(state.value(), "hello");
}

#[test]
fn every_widget_builds_lays_out_and_paints_in_one_frame() {
    let theme = Theme::light();
    let (mut a, mut b, mut c, mut d) = (true, false, 0.3_f32, 2.0_f64);
    let mut open = true;
    let mut h = Harness::new().with_theme(theme);
    for _ in 0..3 {
        h.frame(Input::None, |ui| {
            Panel::new().show(ui, |p| {
                p.child().build(Label::heading("Heading"));
                p.child()
                    .build(Label::new("A long paragraph that wraps.").wrap(true));
                p.child().build(Label::caption("caption"));
                p.child().build(Separator::new());
                {
                    let mut row = p
                        .child()
                        .layout(flex::row().gap(theme.gap).align(Align::Center));
                    row.child().build(Button::new("Default"));
                    row.child()
                        .build(Button::new("Primary").variant(ButtonVariant::Primary));
                    row.child()
                        .build(Button::new("Subtle").variant(ButtonVariant::Subtle));
                    row.child().build(Separator::new().vertical(true));
                    space(&mut row, 4.0);
                    spring(&mut row);
                    row.child().build(Link::new("link"));
                }
                p.child().build(Checkbox::new(&mut a, "check"));
                p.child().build(Switch::new(&mut b).text("switch"));
                p.child().build(Slider::new(&mut c, 0.0, 1.0));
                p.child()
                    .build(DragValue::new(&mut d).decimals(1).suffix(" px"));
                p.child().build(ProgressBar::new(0.4));
                Collapsing::new("Section", &mut open).show(p.child(), |body| {
                    body.child().build(Label::new("inside"));
                });
            });
        });
    }
}

#[test]
fn a_slider_follows_a_finger() {
    let theme = Theme::dark();
    let mut value = 0.0;
    let mut h = Harness::new();
    let width = 110.0;
    let build = |ui: Ui<'_, Context>, value: &mut f32| {
        column(ui, |c| {
            c.child().build(Slider::new(value, 0.0, 1.0).width(width))
        })
    };
    h.frame(Input::None, |ui| build(ui, &mut value));
    let knob = theme.text_size;
    let left = knob / 2.0;
    let travel = width - knob;
    h.frame(touch(TouchPhase::Down, left, 10.0), |ui| {
        build(ui, &mut value)
    });
    assert_eq!(value, 0.0);
    for t in [0.25_f32, 0.5, 0.75] {
        let x = left + travel * t;
        h.frame(touch(TouchPhase::Move, x, 10.0), |ui| build(ui, &mut value));
        assert!((value - t).abs() < 0.01, "at {t}: {value}");
    }
    // Lifting the finger farther along counts too.
    h.frame(touch(TouchPhase::Up, width, 10.0), |ui| {
        build(ui, &mut value)
    });
    assert_eq!(value, 1.0);
}

#[test]
fn a_drag_value_past_its_limit_and_back_returns_to_where_it_was() {
    let mut value = 90.0;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, value: &mut f64| {
        column(ui, |c| {
            c.child().build(DragValue::new(value).min(0.0).max(100.0))
        })
    };
    h.frame(Input::None, |ui| build(ui, &mut value));
    h.frame(down(20.0, 10.0), |ui| build(ui, &mut value));
    assert!(h.frame(moved(70.0, 10.0), |ui| build(ui, &mut value)));
    assert_eq!(value, 100.0);
    h.frame(moved(20.0, 10.0), |ui| build(ui, &mut value));
    assert_eq!(value, 90.0);
    h.frame(up(20.0, 10.0), |ui| build(ui, &mut value));

    // The next drag starts from the value as it is then.
    value = 10.0;
    h.frame(down(20.0, 10.0), |ui| build(ui, &mut value));
    h.frame(moved(25.0, 10.0), |ui| build(ui, &mut value));
    assert_eq!(value, 15.0);
}

#[cfg(feature = "stateful")]
#[test]
fn a_long_dropdown_scrolls_to_its_last_option() {
    let theme = Theme::dark();
    let options = ["option"; 40];
    let mut state = DropdownState::default();
    let mut selected = 0;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, state: &mut DropdownState, selected: &mut usize| {
        column(ui, |c| {
            c.child().build(Dropdown::new(state, &options, selected))
        })
    };
    // The list is 240 tall, under a button of the control height.
    let bottom = theme.control_height + 2.0 + 240.0 - 10.0;
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected));
    for _ in 0..40 {
        h.frame(wheel(20.0, 100.0, 100.0), |ui| {
            build(ui, &mut state, &mut selected)
        });
    }
    h.click(20.0, bottom, |ui| build(ui, &mut state, &mut selected));
    assert_eq!(selected, 39);
    assert!(!state.is_open());

    // It opens again with that option in view.
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected));
    h.click(20.0, bottom, |ui| build(ui, &mut state, &mut selected));
    assert_eq!(selected, 39);
    assert!(!state.is_open());
}

#[cfg(feature = "text-field")]
#[test]
fn a_click_on_a_text_fields_edge_focuses_it() {
    let theme = Theme::dark();
    let bottom = theme.control_height - 1.0;
    for (x, y) in [(2.0, 13.0), (198.0, 13.0), (100.0, 1.0), (100.0, bottom)] {
        let mut state = TextFieldState::default();
        let mut h = Harness::new();
        let build = |ui: Ui<'_, Context>, state: &mut TextFieldState| {
            column(ui, |c| c.child().build(TextField::new(state)))
        };
        h.click(x, y, |ui| build(ui, &mut state));
        h.frame(Input::Text("a".into()), |ui| build(ui, &mut state));
        assert_eq!(state.value(), "a", "clicked at {x}, {y}");
    }
}

#[test]
fn a_slider_without_a_finite_range_leaves_its_value_alone() {
    for (min, max) in [
        (0.0, f32::NAN),
        (f32::NAN, 1.0),
        (0.0, f32::INFINITY),
        (f32::NEG_INFINITY, 0.0),
    ] {
        let mut value = 0.5;
        let mut h = Harness::new();
        let changed = h.click(40.0, 10.0, |ui| {
            column(ui, |c| c.child().build(Slider::new(&mut value, min, max)))
        });
        assert_eq!(changed, [false; 3], "{min}..{max}");
        assert_eq!(value, 0.5, "{min}..{max}");
    }
}

#[test]
fn a_link_is_clicked_only_while_enabled() {
    for enabled in [true, false] {
        let mut h = Harness::new();
        let [_, _, clicked] = h.click(5.0, 8.0, |ui| {
            column(ui, |c| c.child().build(Link::new("reset").enabled(enabled)))
        });
        assert_eq!(clicked, enabled);
    }
}

#[cfg(feature = "stateful")]
#[test]
fn a_disabled_dropdown_stays_shut() {
    let options = ["Auto", "Always"];
    let mut state = DropdownState::default();
    let mut selected = 0;
    let mut h = Harness::new();
    let build = |ui: Ui<'_, Context>, state: &mut DropdownState, selected: &mut usize, on| {
        column(ui, |c| {
            c.child()
                .build(Dropdown::new(state, &options, selected).enabled(on))
        })
    };
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected, false));
    assert!(!state.is_open());

    // Disabling it closes a list that is open, and it can be used again after.
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected, true));
    assert!(state.is_open());
    h.frame(Input::None, |ui| {
        build(ui, &mut state, &mut selected, false)
    });
    assert!(!state.is_open());
    h.click(10.0, 10.0, |ui| build(ui, &mut state, &mut selected, true));
    assert!(state.is_open());
    assert_eq!(selected, 0);
}

#[cfg(feature = "text-field")]
#[test]
fn a_disabled_text_field_takes_no_typing_and_keeps_its_size() {
    // The second height is too short for the wrapped text, so it has to shrink.
    for (multiline, height) in [(false, 300.0), (true, 300.0), (true, 60.0)] {
        let mut state = TextFieldState::default();
        let mut h = Harness::new();
        // Whether it has focus, and where the thing below it starts.
        let build = |ui: Ui<'_, Context>, state: &mut TextFieldState, on| {
            let ui = ui.constrain(paint::exactly(300.0, height));
            column(ui, |c| {
                let field = TextField::new(state).multiline(multiline).enabled(on);
                let focused = c.child().build(field).focused;
                let mut below = c.child().constrain(paint::exactly(10.0, 20.0));
                let below = {
                    below.insert(());
                    below.area().map(|area| area.y)
                };
                (focused, below)
            })
        };
        let text = "several words, enough of them to wrap onto more lines";
        h.click(20.0, 10.0, |ui| build(ui, &mut state, true));
        h.frame(Input::Text(text.into()), |ui| build(ui, &mut state, true));
        h.frame(Input::None, |ui| build(ui, &mut state, true));
        let (focused, enabled_below) = h.frame(Input::None, |ui| build(ui, &mut state, true));
        assert!(focused);

        // Disabled while it has focus, it loses it.
        h.frame(Input::None, |ui| build(ui, &mut state, false));
        h.click(20.0, 10.0, |ui| build(ui, &mut state, false));
        let (focused, below) = h.frame(Input::Text("more".into()), |ui| {
            build(ui, &mut state, false)
        });
        assert!(!focused);
        assert_eq!(state.value(), text);
        assert!(below.is_some());
        assert_eq!(
            below, enabled_below,
            "multiline: {multiline}, {height} tall"
        );

        h.frame(Input::None, |ui| build(ui, &mut state, true));
        h.frame(Input::Text("more".into()), |ui| build(ui, &mut state, true));
        assert_eq!(state.value(), text, "focus does not come back by itself");
    }
}

#[test]
fn widgets_take_the_contexts_theme_and_with_theme_swaps_it_for_a_while() {
    let tall = Theme {
        control_height: 60.0,
        ..Theme::dark()
    };
    let short = Theme {
        control_height: 40.0,
        ..Theme::light()
    };
    let mut h = Harness::new().with_theme(tall);
    let build = |ui: Ui<'_, Context>| {
        column(ui, |c| {
            let height = |c: &mut Flex<'_, Context>| {
                let child = c.child();
                let height = child.area().map(|area| area.height);
                child.build(Button::new("Save"));
                height
            };
            // A button in the context's theme, one in another, and one after.
            let before = height(c);
            let (during, inner) = with_theme(c, short, |c| (height(c), *c.context().theme()));
            assert_eq!(inner, short);
            assert_eq!(*c.context().theme(), tall);
            [before, during, height(c)]
        })
    };
    h.frame(Input::None, build);
    let heights = h.frame(Input::None, build);
    assert_eq!(heights, [Some(60.0), Some(40.0), Some(60.0)]);
}
