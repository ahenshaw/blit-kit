//! Every widget in the kit, in a window.
//!
//!     cargo run --example gallery
//!
//! The dropdown at the top changes the theme.

use blit::Sides;
use blit_desktop::winit::dpi::LogicalSize;
use blit_desktop::{Application, Config, DesktopContext, WindowAttributes, cpu};
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::*;

type Context = Themed<DesktopContext<cpu::Backend>>;
type Ui<'a> = blit::Ui<'a, Context>;

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Circle,
    Square,
    Star,
}

struct Gallery {
    theme: usize,
    themes: DropdownState,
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
            theme: 0,
            themes: DropdownState::default(),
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

    fn show(&mut self, mut ui: Ui<'_>) {
        let (_, theme) = Theme::BUILT_IN[self.theme];
        let theme = theme();
        *ui.context_mut().theme_mut() = theme;
        let mut root = ui
            .layout(flex::column().gap(12.0).align(Align::Stretch))
            .pad(16.0);
        root.insert(blit_kit::blit_gui::rectangle::Rectangle::new().background(theme.background));
        {
            let mut top = root
                .child()
                .layout(flex::row().gap(12.0).align(Align::Center));
            top.child().build(Label::heading("blit-kit"));
            top.child()
                .build(Label::caption("themed controls for blit"));
            spring(&mut top);
            let names = Theme::BUILT_IN.map(|(name, _)| name);
            top.child()
                .build(Dropdown::new(&mut self.themes, &names, &mut self.theme));
        }
        let mut columns = root
            .child()
            .item(flex::item().grow())
            .layout(flex::row().gap(12.0).align(Align::Stretch));
        Panel::new().show(columns.child().item(flex::item().grow()), |p| {
            p.child()
                .build(Label::new("Buttons").size(TextSize::Heading));
            {
                let mut row = p
                    .child()
                    .layout(flex::row().gap(theme.gap).align(Align::Center));
                if row.child().build(Button::new("Default")).clicked {
                    self.clicks += 1;
                }
                if row
                    .child()
                    .build(Button::new("Primary").variant(ButtonVariant::Primary))
                    .clicked
                {
                    self.clicks += 1;
                }
                if row
                    .child()
                    .build(Button::new("Subtle").variant(ButtonVariant::Subtle))
                    .clicked
                {
                    self.clicks += 1;
                }
                row.child().build(Separator::new().vertical(true));
                row.child().build(Button::new("Selected").selected(true));
                row.child().build(Button::new("Disabled").enabled(false));
            }
            let clicks = format!("Clicked {} times.", self.clicks);
            {
                let mut row = p
                    .child()
                    .layout(flex::row().gap(theme.gap).align(Align::Center));
                row.child().build(Label::caption(&clicks));
                if row.child().build(Link::new("reset")) {
                    self.clicks = 0;
                }
            }
            p.child().build(Separator::new());
            p.child()
                .build(Label::new("Toggles").size(TextSize::Heading));
            p.child()
                .build(Checkbox::new(&mut self.grid, "Show the grid"));
            p.child()
                .build(Switch::new(&mut self.snap).text("Snap to it"));
            p.child()
                .build(Checkbox::new(&mut self.disabled, "Can't touch this").enabled(false));
            {
                let mut row = p.child().layout(flex::row().gap(14.0).align(Align::Center));
                for (shape, name) in [
                    (Shape::Circle, "Circle"),
                    (Shape::Square, "Square"),
                    (Shape::Star, "Star"),
                ] {
                    row.child().build(Radio::new(&mut self.shape, shape, name));
                }
            }
            p.child().build(Separator::new());
            p.child()
                .build(Label::new("Values").size(TextSize::Heading));
            labelled(p, "Volume", |row| {
                row.child().build(Slider::new(&mut self.volume, 0.0, 1.0));
            });
            labelled(p, "Steps", |row| {
                row.child().build(
                    Slider::new(&mut self.steps, 0.0, 10.0)
                        .step(1.0)
                        .decimals(0),
                );
            });
            labelled(p, "Width", |row| {
                row.child().build(
                    DragValue::new(&mut self.width)
                        .speed(0.1)
                        .min(0.0)
                        .max(100.0)
                        .decimals(1)
                        .suffix(" px"),
                );
            });
            labelled(p, "Progress", |row| {
                row.child().build(ProgressBar::new(self.volume));
            });
        });
        Panel::new().show(columns.child().item(flex::item().grow()), |p| {
            p.child()
                .build(Label::new("Stateful").size(TextSize::Heading));
            p.child().build(Label::caption(
                "These keep state of their own, which the app owns and passes in.",
            ));
            labelled(p, "Mode", |row| {
                row.child()
                    .build(Dropdown::new(&mut self.modes, &MODES, &mut self.mode));
            });
            labelled(p, "Name", |row| {
                row.child()
                    .build(TextField::new(&mut self.name).placeholder("Your name"));
            });
            let greeting = match self.name.value().trim() {
                "" => String::from("Type a name above."),
                name => format!("Hello, {name}. Mode: {}.", MODES[self.mode]),
            };
            p.child().build(Label::caption(&greeting));
            p.child().build(
                TextField::new(&mut self.notes)
                    .placeholder("Notes, over several lines")
                    .multiline(true)
                    .width(320.0),
            );
            Collapsing::new("A scrolled list", &mut self.more).show(p.child(), |body| {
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
                ScrollPanel::new(scroll).show(frame.child().item(flex::item().grow()), |ui| {
                    let mut list = ui
                        .layout(flex::column().align(Align::Stretch))
                        .pad(Sides::xy(8.0, 4.0));
                    for i in 1..=30 {
                        let line = format!("Row {i}");
                        list.child().build(Label::new(&line));
                    }
                });
            });
        });
    }
}

/// `field` after a label of a fixed width, so a column of them lines up.
fn labelled(
    parent: &mut Flex<'_, Context>,
    text: &str,
    field: impl FnOnce(&mut Flex<'_, Context>),
) {
    let gap = parent.context().theme().gap;
    let mut row = parent
        .child()
        .layout(flex::row().gap(gap).align(Align::Center));
    row.child()
        .constrain(blit::Constraints {
            min: blit::Size::new(72.0, 0.0),
            max: blit::Size::new(72.0, f32::INFINITY),
        })
        .build(Label::new(text).weak(true));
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
        context: Themed::new(DesktopContext::new(graphics), Theme::dark()),
    };
    blit_desktop::run(config, |_, _, _| App(Gallery::new()))
}
