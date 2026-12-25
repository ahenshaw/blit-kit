//! Draws the pictures in the widget documentation, without a window.
//!
//!     cargo run --release --example screenshots
//!
//! Writes `docs/images/<name>-dark.png` and `<name>-light.png`, at twice the
//! logical size. Text is set in the system's fonts, so another machine may
//! give slightly different pictures.

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::time::Duration;

use blit::input::{Input, Key, KeyInput, Modifiers, MouseButton, ScrollPhase};
use blit::{Constraints, FrameInfo, FrameStore, FrameStoreMut, LogicalRect, Paint, Point, Size};
use blit::{Sides, Tree};
use blit_cpu::{Renderer, RendererConfig, VecBuffer, Xrgb8888};
use blit_kit::blit_gui::color::Color;
use blit_kit::blit_gui::rectangle::Rectangle;
use blit_kit::blit_gui::text::TextSystem;
use blit_kit::blit_widget::layout::{Align, flex};
use blit_kit::*;

/// Pixels to a logical unit.
const SCALE: f32 = 2.0;
/// Room around the widgets in a picture. The first widget starts here.
const MARGIN: f32 = 16.0;

/// A context that draws into memory.
struct Offscreen(Renderer<VecBuffer<Xrgb8888>>);

type Context = Themed<Offscreen>;
type Row<'a> = Flex<'a, Context>;

impl blit::Context for Offscreen {
    type Scalar = f32;
}

impl blit::HasFrameStore for Offscreen {
    fn store(&self) -> &FrameStore {
        self.0.store()
    }

    fn store_mut(&mut self) -> FrameStoreMut<'_> {
        self.0.store_mut()
    }
}

impl blit_kit::blit_gui::Context for Offscreen {
    fn text(&mut self) -> &mut dyn TextSystem {
        self.0.text()
    }
}

impl blit_kit::blit_widget::Context for Offscreen {
    const SLOP: f32 = 6.0;
    const MOUSE_SLOP: f32 = 2.0;
}

impl blit_kit::blit_widget::Clipboard for Offscreen {
    fn copy(&mut self, _: &str) {}

    fn request_paste(&mut self) {}

    fn paste(&self) -> Option<&str> {
        None
    }
}

impl<T> Paint<T> for Offscreen
where
    Renderer<VecBuffer<Xrgb8888>>: Paint<T>,
{
    fn paint(&mut self, area: LogicalRect, command: &T) {
        self.0.paint(area, command);
    }
}

/// A picture, or part of one.
struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<Xrgb8888>,
}

impl Picture {
    /// `parts` from left to right, all as tall as each other.
    fn beside(parts: Vec<Self>) -> Self {
        let height = parts[0].height;
        assert!(parts.iter().all(|part| part.height == height));
        let mut pixels = Vec::new();
        for y in 0..height {
            for part in &parts {
                pixels.extend_from_slice(&part.pixels[y * part.width..][..part.width]);
            }
        }
        Self {
            width: parts.iter().map(|part| part.width).sum(),
            height,
            pixels,
        }
    }

    /// `parts` from top to bottom, all as wide as each other.
    fn stacked(parts: Vec<Self>) -> Self {
        let width = parts[0].width;
        assert!(parts.iter().all(|part| part.width == width));
        Self {
            width,
            height: parts.iter().map(|part| part.height).sum(),
            pixels: parts.into_iter().flat_map(|part| part.pixels).collect(),
        }
    }

    fn save(&self, name: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/images")
            .join(format!("{name}.png"));
        let file = File::create(&path).expect("docs/images can be written to");
        let mut encoder =
            png::Encoder::new(BufWriter::new(file), self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        let bytes: Vec<u8> = self
            .pixels
            .iter()
            .flat_map(|pixel| {
                let [_, red, green, blue] = pixel.raw().to_be_bytes();
                [red, green, blue]
            })
            .collect();
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&bytes))
            .expect("the picture can be encoded");
        println!(
            "{name}: {} x {}",
            self.width as f32 / SCALE,
            self.height as f32 / SCALE
        );
    }
}

/// Draw what `build` puts in a column `width` by `height`, after giving it
/// `inputs` one frame at a time.
fn draw(
    theme: Theme,
    (width, height): (f32, f32),
    inputs: Vec<Input<f32>>,
    mut build: impl FnMut(&mut Row<'_>),
) -> Picture {
    let (w, h) = ((width * SCALE) as usize, (height * SCALE) as usize);
    let text = Box::new(blit_text_parley::Backend::default());
    let mut renderer = Renderer::new(VecBuffer::new(w, h), text, RendererConfig::default());
    renderer.set_scale(SCALE);
    let mut context = Themed::new(Offscreen(renderer), theme);
    let mut tree = Tree::default();
    let mut now = Duration::from_secs(1);
    // One frame to lay things out before the input, and a few after it for
    // the widgets to settle.
    let frames = std::iter::once(Input::None)
        .chain(inputs)
        .chain(std::iter::repeat_with(|| Input::None).take(4));
    for input in frames {
        now += Duration::from_millis(16);
        let info = FrameInfo::new(Size::new(width, height));
        tree.build(
            &mut context,
            info,
            now,
            input,
            |ui: blit::Ui<'_, Context>| {
                let mut column = ui
                    .constrain(exactly(width, height))
                    .layout(flex::column().gap(10.0).align(Align::Start))
                    .pad(MARGIN);
                column.insert(Rectangle::new().background(theme.background));
                build(&mut column);
            },
        );
        tree.layout(&mut context);
        tree.paint(
            &mut context,
            |cx, area, radius| cx.context.0.push_clip(area, radius),
            |cx| cx.context.0.pop_clip(),
        );
        context.context.0.render(0);
    }
    Picture {
        width: w,
        height: h,
        pixels: context.context.0.buffer().pixels().to_vec(),
    }
}

fn exactly(width: f32, height: f32) -> Constraints<f32> {
    let size = Size::new(width, height);
    Constraints {
        min: size,
        max: size,
    }
}

/// Constraints for something `width` wide and as tall as it needs.
fn wide(width: f32) -> Constraints<f32> {
    Constraints {
        min: Size::new(width, 0.0),
        max: Size::new(width, f32::INFINITY),
    }
}

/// A row in `parent`.
fn row<'a>(parent: &'a mut Row<'_>, gap: f32) -> Row<'a> {
    parent
        .child()
        .layout(flex::row().gap(gap).align(Align::Center))
}

/// Inputs that leave the pointer over `(x, y)`.
fn hover(x: f32, y: f32) -> Vec<Input<f32>> {
    vec![Input::MouseMove {
        position: Point::new(x, y),
        modifiers: Modifiers::NONE,
    }]
}

/// Inputs that leave the primary button held at `(x, y)`.
fn hold(x: f32, y: f32) -> Vec<Input<f32>> {
    let mut inputs = hover(x, y);
    inputs.push(Input::MouseDown {
        position: Point::new(x, y),
        button: MouseButton::Primary,
        modifiers: Modifiers::NONE,
    });
    inputs
}

/// Inputs that click at `(x, y)`.
fn click(x: f32, y: f32) -> Vec<Input<f32>> {
    let mut inputs = hold(x, y);
    inputs.push(Input::MouseUp {
        position: Point::new(x, y),
        button: MouseButton::Primary,
        modifiers: Modifiers::NONE,
        leave: false,
    });
    inputs
}

/// What the pointer is doing to the first widget in a picture.
#[derive(Clone, Copy)]
enum Pointer {
    Away,
    Over,
    Down,
}

impl Pointer {
    fn inputs(self) -> Vec<Input<f32>> {
        let (x, y) = (MARGIN + 6.0, MARGIN + 12.0);
        match self {
            Self::Away => Vec::new(),
            Self::Over => hover(x, y),
            Self::Down => hold(x, y),
        }
    }
}

/// One widget with a caption under it.
fn captioned(
    theme: Theme,
    width: f32,
    pointer: Pointer,
    caption: &str,
    mut build: impl FnMut(blit::Ui<'_, Context>),
) -> Picture {
    draw(theme, (width, 78.0), pointer.inputs(), |column| {
        column.child().build(&mut build);
        column.child().build(Label::caption(caption));
    })
}

fn main() {
    for (theme, suffix) in [(Theme::dark(), "dark"), (Theme::light(), "light")] {
        let save = |name: &str, picture: Picture| picture.save(&format!("{name}-{suffix}"));
        save("label", label(theme));
        save("separator", separator(theme));
        save("progress-bar", progress_bar(theme));
        save("button", button(theme));
        save("button-states", button_states(theme));
        save("button-left-aligned", button_left_aligned(theme));
        save("link", link(theme));
        save("checkbox", checkbox(theme));
        save("radio", radio(theme));
        save("switch", switch(theme));
        save("slider", slider(theme));
        save("drag-value", drag_value(theme));
        save("panel", panel(theme));
        save("collapsing", collapsing(theme));
        save("scroll-panel", scroll_panel(theme));
        save("space", space_and_spring(theme));
        save("dropdown", dropdown(theme));
        save("text-field", text_field(theme));
        save("text-field-multiline", text_field_multiline(theme));
    }
    let accent = Color::rgb(0x3E, 0x9B, 0x5F);
    let navy = Color::rgb(0x14, 0x1E, 0x33);
    themes(
        172.0,
        [
            ("dark()", Theme::dark()),
            ("light()", Theme::light()),
            ("from_background(navy)", Theme::from_background(navy)),
            ("with_accent(green)", Theme::dark().with_accent(accent)),
        ],
    )
    .save("theme");
    themes(
        188.0,
        [
            ("slate()", Theme::slate()),
            ("frost()", Theme::frost()),
            ("charcoal()", Theme::charcoal()),
            ("paper()", Theme::paper()),
        ],
    )
    .save("theme-elegance");
}

fn label(theme: Theme) -> Picture {
    draw(theme, (260.0, 220.0), Vec::new(), |column| {
        column.child().build(Label::heading("Heading"));
        column.child().build(Label::new("Body text"));
        column.child().build(Label::caption("Caption"));
        column
            .child()
            .build(Label::new("Disk almost full").color(theme.warning));
        column
            .child()
            .constrain(wide(200.0))
            .build(Label::new("One line, cut short with an ellipsis"));
        column
            .child()
            .constrain(wide(200.0))
            .build(Label::new("Wrapped at word boundaries to the width it is given").wrap(true));
    })
}

fn separator(theme: Theme) -> Picture {
    draw(theme, (300.0, 100.0), Vec::new(), |column| {
        let mut body = column
            .child()
            .constrain(wide(268.0))
            .layout(flex::column().gap(10.0).align(Align::Stretch));
        {
            let mut row = row(&mut body, theme.gap);
            row.child().build(Button::new("Cut"));
            row.child().build(Button::new("Copy"));
            row.child().build(Separator::new().vertical(true));
            row.child().build(Button::new("Undo"));
        }
        body.child().build(Separator::new());
        body.child().build(Label::new("Below the line"));
    })
}

fn progress_bar(theme: Theme) -> Picture {
    draw(theme, (300.0, 100.0), Vec::new(), |column| {
        for (fraction, height, text) in [(0.25, 6.0, "25%"), (0.6, 6.0, "60%"), (0.8, 12.0, "80%")]
        {
            let mut row = row(column, 10.0);
            row.child()
                .build(ProgressBar::new(fraction).width(220.0).height(height));
            // Fixed, as blit may cut a label short at a fractional position.
            row.child()
                .constrain(wide(30.0))
                .build(Label::caption(text));
        }
    })
}

fn button(theme: Theme) -> Picture {
    draw(theme, (232.0, 58.0), Vec::new(), |column| {
        let mut row = row(column, theme.gap);
        row.child()
            .build(Button::new("Save").variant(ButtonVariant::Primary));
        row.child().build(Button::new("Save as..."));
        row.child()
            .build(Button::new("Cancel").variant(ButtonVariant::Subtle));
    })
}

fn button_states(theme: Theme) -> Picture {
    let states = [
        ("Normal", Pointer::Away, false, true),
        ("Hovered", Pointer::Over, false, true),
        ("Pressed", Pointer::Down, false, true),
        ("Selected", Pointer::Away, true, true),
        ("Disabled", Pointer::Away, false, false),
    ];
    let variants = [
        ("Default", ButtonVariant::Default),
        ("Primary", ButtonVariant::Primary),
        ("Subtle", ButtonVariant::Subtle),
    ];
    let rows = variants.map(|(name, variant)| {
        let cells = states.map(|(caption, pointer, selected, enabled)| {
            captioned(theme, 104.0, pointer, caption, |ui| {
                ui.build(
                    Button::new(name)
                        .variant(variant)
                        .selected(selected)
                        .enabled(enabled),
                );
            })
        });
        Picture::beside(cells.into())
    });
    Picture::stacked(rows.into())
}

fn button_left_aligned(theme: Theme) -> Picture {
    draw(theme, (212.0, 114.0), Vec::new(), |column| {
        let mut list = column
            .child()
            .constrain(wide(180.0))
            .layout(flex::column().gap(2.0).align(Align::Stretch));
        for (index, name) in ["Inbox", "Drafts", "Archive"].into_iter().enumerate() {
            list.child().build(
                Button::new(name)
                    .variant(ButtonVariant::Subtle)
                    .left_aligned(true)
                    .selected(index == 0),
            );
        }
    })
}

fn link(theme: Theme) -> Picture {
    let cells = [
        ("Normal", Pointer::Away, true),
        ("Hovered", Pointer::Over, true),
        ("Disabled", Pointer::Away, false),
    ];
    let cells = cells.map(|(caption, pointer, enabled)| {
        captioned(theme, 130.0, pointer, caption, |ui| {
            ui.build(Link::new("Release notes").enabled(enabled));
        })
    });
    Picture::beside(cells.into())
}

fn checkbox(theme: Theme) -> Picture {
    let cells = [
        ("Off", Pointer::Away, false, true),
        ("Hovered", Pointer::Over, false, true),
        ("On", Pointer::Away, true, true),
        ("Disabled, off", Pointer::Away, false, false),
        ("Disabled, on", Pointer::Away, true, false),
    ];
    let cells = cells.map(|(caption, pointer, mut value, enabled)| {
        captioned(theme, 116.0, pointer, caption, |ui| {
            ui.build(Checkbox::new(&mut value, "Show grid").enabled(enabled));
        })
    });
    Picture::beside(cells.into())
}

fn radio(theme: Theme) -> Picture {
    let mut align = "Left";
    draw(theme, (290.0, 92.0), Vec::new(), |column| {
        for enabled in [true, false] {
            let mut row = row(column, 14.0);
            for choice in ["Left", "Center", "Right"] {
                row.child()
                    .build(Radio::new(&mut align, choice, choice).enabled(enabled));
            }
            if !enabled {
                row.child().build(Label::caption("Disabled"));
            }
        }
    })
}

fn switch(theme: Theme) -> Picture {
    let cells = [
        ("Off", Pointer::Away, false, true),
        ("Hovered", Pointer::Over, false, true),
        ("On", Pointer::Away, true, true),
        ("Disabled, off", Pointer::Away, false, false),
        ("Disabled, on", Pointer::Away, true, false),
    ];
    let cells = cells.map(|(caption, pointer, mut value, enabled)| {
        captioned(theme, 108.0, pointer, caption, |ui| {
            ui.build(Switch::new(&mut value).text("Wi-Fi").enabled(enabled));
        })
    });
    Picture::beside(cells.into())
}

fn slider(theme: Theme) -> Picture {
    let (mut volume, mut stars, mut zoom, mut off) = (0.6, 4.0, 0.3, 0.45);
    draw(theme, (330.0, 166.0), Vec::new(), |column| {
        let mut field = |text: &str, slider: Slider<'_>| {
            let mut row = row(column, theme.gap);
            row.child()
                .constrain(wide(80.0))
                .build(Label::new(text).weak(true));
            row.child().build(slider);
        };
        field("Default", Slider::new(&mut volume, 0.0, 1.0));
        field(
            "Stepped",
            Slider::new(&mut stars, 0.0, 10.0).step(1.0).decimals(0),
        );
        field(
            "No value",
            Slider::new(&mut zoom, 0.0, 1.0).show_value(false),
        );
        field("Disabled", Slider::new(&mut off, 0.0, 1.0).enabled(false));
    })
}

fn drag_value(theme: Theme) -> Picture {
    let cells = [
        ("Normal", Pointer::Away, true),
        ("Hovered", Pointer::Over, true),
        ("Dragged", Pointer::Down, true),
        ("Disabled", Pointer::Away, false),
    ];
    let cells = cells.map(|(caption, pointer, enabled)| {
        let mut inputs = pointer.inputs();
        if matches!(pointer, Pointer::Down) {
            inputs.extend(hover(MARGIN + 40.0, MARGIN + 12.0));
        }
        let mut width = 12.0;
        draw(theme, (112.0, 78.0), inputs, |column| {
            column.child().build(
                DragValue::new(&mut width)
                    .speed(0.1)
                    .min(0.0)
                    .max(100.0)
                    .decimals(1)
                    .suffix(" px")
                    .enabled(enabled),
            );
            column.child().build(Label::caption(caption));
        })
    });
    Picture::beside(cells.into())
}

fn panel(theme: Theme) -> Picture {
    let mut grid = true;
    let mut opacity = 0.8;
    draw(theme, (440.0, 138.0), Vec::new(), |column| {
        let mut row = column
            .child()
            .layout(flex::row().gap(12.0).align(Align::Stretch));
        Panel::new().show(row.child().constrain(wide(220.0)), |panel| {
            panel.child().build(Label::heading("Canvas"));
            panel.child().build(Checkbox::new(&mut grid, "Show grid"));
            panel.child().build(Slider::new(&mut opacity, 0.0, 1.0));
        });
        let tint = theme::mix(theme.surface, theme.warning, 0.25);
        Panel::new().fill(tint).outline(false).padding(12.0).show(
            row.child().constrain(wide(176.0)),
            |panel| {
                panel.child().build(Label::new("Unsaved changes"));
                panel
                    .child()
                    .build(Label::caption("A fill of its own, no outline"));
            },
        );
    })
}

fn collapsing(theme: Theme) -> Picture {
    let cells = [false, true].map(|mut open| {
        let (mut wrap, mut numbers) = (true, false);
        draw(theme, (230.0, 122.0), Vec::new(), |column| {
            let ui = column.child().constrain(wide(198.0));
            Collapsing::new("Advanced", &mut open).show(ui, |body| {
                body.child().build(Checkbox::new(&mut wrap, "Wrap lines"));
                body.child()
                    .build(Checkbox::new(&mut numbers, "Line numbers"));
            });
        })
    });
    Picture::beside(cells.into())
}

fn scroll_panel(theme: Theme) -> Picture {
    let mut scroll = ScrollState::default();
    let wheel = Input::Scroll {
        position: Point::new(MARGIN + 60.0, MARGIN + 60.0),
        delta: Point::new(0.0, 40.0),
        modifiers: Modifiers::NONE,
        continuous: true,
        phase: ScrollPhase::Moved,
    };
    draw(theme, (272.0, 172.0), vec![wheel], |column| {
        let mut frame = column
            .child()
            .constrain(exactly(240.0, 140.0))
            .layout(flex::column().align(Align::Stretch));
        frame.insert(Rectangle::new().background(theme.field));
        let view = frame.child().item(flex::item().grow());
        ScrollPanel::new(&mut scroll).show(view, |ui| {
            let mut list = ui
                .layout(flex::column().gap(4.0).align(Align::Stretch))
                .pad(Sides::xy(8.0, 4.0));
            for i in 1..=20 {
                list.child().build(Label::new(&format!("Track {i}")));
            }
        });
    })
}

fn space_and_spring(theme: Theme) -> Picture {
    draw(theme, (432.0, 76.0), Vec::new(), |column| {
        Panel::new().show(column.child().constrain(wide(400.0)), |panel| {
            let mut bar = panel
                .child()
                .layout(flex::row().gap(theme.gap).align(Align::Center));
            bar.child().build(Button::new("Open"));
            bar.child().build(Button::new("Save"));
            space(&mut bar, 24.0);
            bar.child().build(Button::new("Undo"));
            spring(&mut bar);
            bar.child().build(Button::new("Help"));
        });
    })
}

fn dropdown(theme: Theme) -> Picture {
    const MODES: [&str; 4] = ["Automatic", "Always", "Never", "Only when idle"];
    let cells = [
        ("Closed", false, true),
        ("Open", true, true),
        ("Disabled", false, false),
    ];
    let cells = cells.map(|(caption, open, enabled)| {
        let mut state = DropdownState::default();
        let mut mode = 0;
        let inputs = if open {
            let mut inputs = click(MARGIN + 20.0, MARGIN + 12.0);
            // Over the third option.
            inputs.extend(hover(MARGIN + 20.0, MARGIN + 26.0 + 2.0 + 3.0 + 60.0));
            inputs
        } else {
            Vec::new()
        };
        draw(theme, (192.0, 164.0), inputs, |column| {
            column
                .child()
                .build(Dropdown::new(&mut state, &MODES, &mut mode).enabled(enabled));
            if !open {
                column.child().build(Label::caption(caption));
            }
        })
    });
    Picture::beside(cells.into())
}

fn text_field(theme: Theme) -> Picture {
    let select = |key| {
        Input::Key(KeyInput {
            modifiers: Modifiers::SHIFT,
            ..KeyInput::new(key)
        })
    };
    let focus = || click(MARGIN + 150.0, MARGIN + 12.0);
    let mut selecting = focus();
    selecting.extend((0..8).map(|_| select(Key::ArrowLeft)));
    let cells = [
        ("Empty", "", Vec::new(), true),
        ("Focused", "Ada Lovelace", focus(), true),
        ("Selected text", "Ada Lovelace", selecting, true),
        ("Disabled", "Ada Lovelace", Vec::new(), false),
    ];
    let mut cells = cells.map(|(caption, value, inputs, enabled)| {
        let mut state = TextFieldState::default();
        state.set_value(value);
        Some(draw(theme, (232.0, 78.0), inputs, |column| {
            column.child().build(
                TextField::new(&mut state)
                    .placeholder("Your name")
                    .enabled(enabled),
            );
            column.child().build(Label::caption(caption));
        }))
    });
    let mut pair = |a: usize, b: usize| {
        Picture::beside(vec![cells[a].take().unwrap(), cells[b].take().unwrap()])
    };
    Picture::stacked(vec![pair(0, 1), pair(2, 3)])
}

fn text_field_multiline(theme: Theme) -> Picture {
    let mut state = TextFieldState::default();
    state.set_value("Milk, eggs and bread.\nA long line wraps to the width of the field.");
    draw(theme, (292.0, 96.0), Vec::new(), |column| {
        column.child().build(
            TextField::new(&mut state)
                .placeholder("Notes")
                .multiline(true)
                .width(260.0),
        );
    })
}

/// The same few widgets in four themes.
fn themes(height: f32, themes: [(&str, Theme); 4]) -> Picture {
    let cells = themes.map(|(name, theme)| {
        let (mut on, mut value) = (true, 0.6);
        draw(theme, (212.0, height), Vec::new(), |column| {
            column.child().build(Label::caption(name));
            Panel::new().show(column.child().constrain(wide(180.0)), |panel| {
                {
                    let mut row = row(panel, theme.gap);
                    row.child()
                        .build(Button::new("OK").variant(ButtonVariant::Primary));
                    row.child().build(Button::new("Cancel"));
                }
                panel.child().build(Checkbox::new(&mut on, "Checkbox"));
                panel
                    .child()
                    .build(Slider::new(&mut value, 0.0, 1.0).width(120.0));
            });
        })
    });
    let [a, b, c, d] = cells;
    Picture::stacked(vec![
        Picture::beside(vec![a, b]),
        Picture::beside(vec![c, d]),
    ])
}
