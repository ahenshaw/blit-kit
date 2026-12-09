//! Every widget in the kit, in a window.
//!
//!     cargo run --example gallery
//!
//! The switch at the top flips between the dark and the light theme.

use blit::Sides;
use blit_desktop::winit::dpi::LogicalSize;
use blit_desktop::{Application, Config, DesktopContext, WindowAttributes, cpu};
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::*;

type Context = DesktopContext<cpu::Backend>;
type Ui<'a> = blit::Ui<'a, Context>;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Circle,
    Square,
    Star,
}

struct Gallery {
    dark: bool,
    clicks: u32,
    grid: bool,
    snap: bool,
    disabled: bool,
    shape: Shape,
    volume: f32,
    steps: f32,
    width: f64,
    mode: usize,
    modes: DropdownState,
    name: TextFieldState,
    notes: TextFieldState,
    scroll: ScrollState,
    more: bool,
}

const MODES: [&str; 4] = ["Automatic", "Always", "Never", "Only when idle"];

impl Gallery {
    fn new() -> Self {
        Self {
            dark: true,
            clicks: 0,
            grid: true,
            snap: false,
            disabled: false,
            shape: Shape::Square,
            volume: 0.6,
            steps: 4.0,
            width: 12.0,
            mode: 0,
            modes: DropdownState::default(),
            name: TextFieldState::default(),
            notes: TextFieldState::default(),
            scroll: ScrollState::default(),
            more: true,
        }
    }

    fn show(&mut self, ui: Ui<'_>) {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let theme = &theme;
        let mut root = ui
            .layout(flex::column().gap(12.0).align(Align::Stretch))
            .pad(16.0);
        root.insert(blit_kit::blit_gui::rectangle::Rectangle::new().background(theme.background));
        {
            let mut top = root
                .child()
                .layout(flex::row().gap(12.0).align(Align::Center));
            top.child().build(Label::heading(theme, "blit-kit"));
            top.child()
                .build(Label::caption(theme, "themed controls for blit"));
            spring(&mut top);
            top.child()
                .build(Switch::new(theme, &mut self.dark).text("Dark"));
        }
        let mut columns = root
            .child()
            .item(flex::item().grow())
            .layout(flex::row().gap(12.0).align(Align::Stretch));
        Panel::new(theme).show(columns.child().item(flex::item().grow()), |p| {
            p.child()
                .build(Label::new(theme, "Buttons").size(TextSize::Heading));
            {
                let mut row = p
                    .child()
                    .layout(flex::row().gap(theme.gap).align(Align::Center));
                if row.child().build(Button::new(theme, "Default")).clicked {
                    self.clicks += 1;
                }
                if row
                    .child()
                    .build(Button::new(theme, "Primary").variant(ButtonVariant::Primary))
                    .clicked
                {
                    self.clicks += 1;
                }
                if row
                    .child()
                    .build(Button::new(theme, "Subtle").variant(ButtonVariant::Subtle))
                    .clicked
                {
                    self.clicks += 1;
                }
                row.child().build(Separator::new(theme).vertical(true));
                row.child()
                    .build(Button::new(theme, "Selected").selected(true));
                row.child()
                    .build(Button::new(theme, "Disabled").enabled(false));
            }
            let clicks = format!("Clicked {} times.", self.clicks);
            {
                let mut row = p
                    .child()
                    .layout(flex::row().gap(theme.gap).align(Align::Center));
                row.child().build(Label::caption(theme, &clicks));
                if row.child().build(Link::new(theme, "reset")) {
                    self.clicks = 0;
                }
            }
            p.child().build(Separator::new(theme));
            p.child()
                .build(Label::new(theme, "Toggles").size(TextSize::Heading));
            p.child()
                .build(Checkbox::new(theme, &mut self.grid, "Show the grid"));
            p.child()
                .build(Checkbox::new(theme, &mut self.snap, "Snap to it"));
            p.child()
                .build(Checkbox::new(theme, &mut self.disabled, "Can't touch this").enabled(false));
            {
                let mut row = p.child().layout(flex::row().gap(14.0).align(Align::Center));
                for (shape, name) in [
                    (Shape::Circle, "Circle"),
                    (Shape::Square, "Square"),
                    (Shape::Star, "Star"),
                ] {
                    row.child()
                        .build(Radio::new(theme, &mut self.shape, shape, name));
                }
            }
            p.child().build(Separator::new(theme));
            p.child()
                .build(Label::new(theme, "Values").size(TextSize::Heading));
            labelled(p, theme, "Volume", |row| {
                row.child()
                    .build(Slider::new(theme, &mut self.volume, 0.0, 1.0));
            });
            labelled(p, theme, "Steps", |row| {
                row.child().build(
                    Slider::new(theme, &mut self.steps, 0.0, 10.0)
                        .step(1.0)
                        .decimals(0),
                );
            });
            labelled(p, theme, "Width", |row| {
                row.child().build(
                    DragValue::new(theme, &mut self.width)
                        .speed(0.1)
                        .min(0.0)
                        .max(100.0)
                        .decimals(1)
                        .suffix(" px"),
                );
            });
            labelled(p, theme, "Progress", |row| {
                row.child().build(ProgressBar::new(theme, self.volume));
            });
        });
        Panel::new(theme).show(columns.child().item(flex::item().grow()), |p| {
            p.child()
                .build(Label::new(theme, "Stateful").size(TextSize::Heading));
            p.child().build(Label::caption(
                theme,
                "These keep state of their own, which the app owns and passes in.",
            ));
            labelled(p, theme, "Mode", |row| {
                row.child().build(Dropdown::new(
                    theme,
                    &mut self.modes,
                    &MODES,
                    &mut self.mode,
                ));
            });
            labelled(p, theme, "Name", |row| {
                row.child()
                    .build(TextField::new(theme, &mut self.name).placeholder("Your name"));
            });
            let greeting = match self.name.value().trim() {
                "" => String::from("Type a name above."),
                name => format!("Hello, {name}. Mode: {}.", MODES[self.mode]),
            };
            p.child().build(Label::caption(theme, &greeting));
            p.child().build(
                TextField::new(theme, &mut self.notes)
                    .placeholder("Notes, over several lines")
                    .multiline(true)
                    .width(320.0),
            );
            Collapsing::new(theme, "A scrolled list", &mut self.more).show(p.child(), |body| {
                let scroll = &mut self.scroll;
                let mut frame = body
                    .child()
                    .constrain(blit::Constraints {
                        min: blit::Size::new(300.0, 140.0),
                        max: blit::Size::new(300.0, 140.0),
                    })
                    .layout(flex::column().align(Align::Stretch));
                frame.insert(
                    blit_kit::blit_gui::rectangle::Rectangle::new().background(theme.field),
                );
                ScrollPanel::new(theme, scroll).show(
                    frame.child().item(flex::item().grow()),
                    |ui| {
                        let mut list = ui
                            .layout(flex::column().align(Align::Stretch))
                            .pad(Sides::xy(8.0, 4.0));
                        for i in 1..=30 {
                            let line = format!("Row {i}");
                            list.child().build(Label::new(theme, &line));
                        }
                    },
                );
            });
        });
    }
}

/// `field` after a label of a fixed width, so a column of them lines up.
fn labelled(
    parent: &mut Flex<'_, Context>,
    theme: &Theme,
    text: &str,
    field: impl FnOnce(&mut Flex<'_, Context>),
) {
    let mut row = parent
        .child()
        .layout(flex::row().gap(theme.gap).align(Align::Center));
    row.child()
        .constrain(blit::Constraints {
            min: blit::Size::new(72.0, 0.0),
            max: blit::Size::new(72.0, f32::INFINITY),
        })
        .build(Label::new(theme, text).weak(true));
    field(&mut row);
}

struct App(Gallery);

impl Application for App {
    type Input = ();
    type Graphics = cpu::Backend;
    type Context = Context;

    fn input(&mut self, _: ()) {}

    fn build(&mut self, ui: Ui<'_>) {
        self.0.show(ui);
    }
}

fn main() -> Result<(), blit_desktop::RunError> {
    let window = WindowAttributes::default()
        .with_title("blit-kit gallery")
        .with_inner_size(LogicalSize::new(980, 620));
    let graphics = cpu::Backend::new(blit_text_parley::Backend::default(), cpu::Config::default());
    let config = Config {
        window,
        context: Context::new(graphics),
    };
    blit_desktop::run(config, |_, _, _| App(Gallery::new()))
}
