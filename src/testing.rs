//! Building widgets frame by frame against a real, windowless blit context,
//! feeding it input as a window would.

extern crate std;

use std::time::Duration;

use blit::input::{Input, Modifiers, MouseButton, TouchPhase};
use blit::{FrameInfo, Point, Size, Tree, Ui};
use blit_desktop::{DesktopContext, GraphicsBackend, cpu};

use crate::{Theme, Themed};

pub(crate) type Context = Themed<DesktopContext<cpu::Backend>>;

/// A tree, its context and a clock.
pub(crate) struct Harness {
    tree: Tree<Context>,
    context: Context,
    now: Duration,
}

impl Harness {
    pub fn new() -> Self {
        let text = blit_text_parley::Backend::default();
        let graphics = cpu::Backend::new(text, cpu::Config::default());
        Self {
            tree: Tree::default(),
            context: Themed::new(DesktopContext::new(graphics), Theme::dark()),
            now: Duration::from_secs(1),
        }
    }

    /// One frame of `build`, with `input` in it, laid out and painted.
    pub fn frame<R>(&mut self, input: Input<f32>, build: impl FnOnce(Ui<'_, Context>) -> R) -> R {
        self.now += Duration::from_millis(16);
        let info = FrameInfo::new(Size::new(400.0, 300.0));
        let out = self
            .tree
            .build(&mut self.context, info, self.now, input, build);
        self.tree.layout(&mut self.context);
        self.tree.paint(
            &mut self.context,
            |cx, area, radius| cx.context.graphics.push_clip(area, radius),
            |cx| cx.context.graphics.pop_clip(),
        );
        out
    }

    /// This harness with another theme.
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.context.theme = theme;
        self
    }

    /// Frames of `build` that press the primary button at `(x, y)` and let
    /// go there, after one to lay things out. Returns what each frame
    /// returned, in order: layout, press, release.
    pub fn click<R>(
        &mut self,
        x: f32,
        y: f32,
        mut build: impl FnMut(Ui<'_, Context>) -> R,
    ) -> [R; 3] {
        let laid_out = self.frame(Input::None, &mut build);
        let pressed = self.frame(down(x, y), &mut build);
        let released = self.frame(up(x, y), &mut build);
        [laid_out, pressed, released]
    }
}

pub(crate) fn down(x: f32, y: f32) -> Input<f32> {
    Input::MouseDown {
        position: Point::new(x, y),
        button: MouseButton::Primary,
        modifiers: Modifiers::NONE,
    }
}

pub(crate) fn up(x: f32, y: f32) -> Input<f32> {
    Input::MouseUp {
        position: Point::new(x, y),
        button: MouseButton::Primary,
        modifiers: Modifiers::NONE,
        leave: false,
    }
}

pub(crate) fn moved(x: f32, y: f32) -> Input<f32> {
    Input::MouseMove {
        position: Point::new(x, y),
        modifiers: Modifiers::NONE,
    }
}

pub(crate) fn touch(phase: TouchPhase, x: f32, y: f32) -> Input<f32> {
    Input::Touch {
        id: 1,
        position: Point::new(x, y),
        phase,
    }
}

#[cfg(feature = "stateful")]
pub(crate) fn wheel(x: f32, y: f32, delta: f32) -> Input<f32> {
    Input::Scroll {
        position: Point::new(x, y),
        delta: Point::new(0.0, delta),
        continuous: false,
        phase: blit::input::ScrollPhase::Moved,
        modifiers: Modifiers::NONE,
    }
}
