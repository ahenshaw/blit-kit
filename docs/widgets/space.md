# `space` and `spring`

These functions add empty space to a row or column. `space` adds a fixed amount.
`spring` fills the remaining space, which pushes the widgets after it to the far
end.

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

## Notes

- The row's own `gap` is added on both sides of a `space` or a `spring`.
- Multiple springs share the remaining space equally. Put one on each side of a
  widget to center it.
- `spring` has no effect if the row or column has no space left over.
