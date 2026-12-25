# Spaces and springs

Good spacing goes unnoticed, which is its reward. Here are two functions that
draw nothing whatever. The first, `space`, leaves a gap of a given size, as stiff
as a board. The second, `spring`, leaves a gap that stretches to use up all the
room that nobody else has claimed.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/space-dark.png">
  <img alt="A toolbar with a gap before Undo, and Help pushed to the right end" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/space-light.png" width="432">
</picture>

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

## Exercises

**1.** **\[10\]** How would you center a single button in a row?

<details>
<summary>Answer</summary>

Put a spring before it and a spring after it. They receive equal shares of the spare room, and the button is caught between them.

</details>

**2.** **\[M20\]** A row contains a button, a spring, a title, another spring, and another button. Is the title centered in the row?

<details>
<summary>Answer</summary>

Only if the two buttons have the same width. The springs are equal, so the title is centered in the space *between* the buttons. If the buttons have widths *p* and *q*, the title is displaced to the right by (*p* − *q*)/2.

</details>
