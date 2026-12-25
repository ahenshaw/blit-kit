# Spaces and springs

Good spacing goes unnoticed, which is its reward. Here are two functions that
draw nothing whatever. The first, `space`, leaves a gap of a given size, as stiff
as a board. The second, `spring`, leaves a gap that stretches to use up all the
room that nobody else has claimed.

<img alt="A toolbar with a gap before Undo, and Help pushed to the right end, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/space-light.png" width="432">
<img alt="A toolbar with a gap before Undo, and Help pushed to the right end, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/space-dark.png" width="432">

```rust
use blit_kit::{Button, Flex, KitContext, space, spring};

fn toolbar<C: KitContext>(bar: &mut Flex<'_, C>) {
    bar.child().build(Button::new("Open"));
    bar.child().build(Button::new("Save"));
    space(bar, 24.0);
    bar.child().build(Button::new("Undo"));
    spring(bar);
    bar.child().build(Button::new("Help"));
}
```

Typesetters will recognize the spring as a kind of *glue*, whose natural width
is zero and whose appetite is boundless. When there are several springs in one
row, they share the spare room equally; and when there is no spare room, they do
nothing.

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> The row's own `gap` is still added on both sides of a space or a spring. In a
row whose `gap` is 6, `space(row, 24.0)` separates its neighbors by 6 + 24 + 6 =
36 units.
