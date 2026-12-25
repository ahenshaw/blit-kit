# Collapsing sections

Not everything needs to be seen all the time. A `Collapsing` section has a
header, and a click on the header hides the contents or brings them back.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/collapsing-dark.png">
  <img alt="A closed section, and the same section open with two checkboxes in it" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/collapsing-light.png" width="460">
</picture>

```rust
use blit_kit::{Checkbox, Collapsing, Flex, KitContext};

fn advanced<C: KitContext>(column: &mut Flex<'_, C>, open: &mut bool, wrap: &mut bool) {
    Collapsing::new("Advanced", open).show(column.child(), |body| {
        body.child().build(Checkbox::new(wrap, "Wrap lines"));
    });
}
```

Whether the section is open is recorded in a `bool` that belongs to your program,
so you can open the section yourself, or remember its state until tomorrow.

## Options

| Option | Default | Effect |
|---|---|---|
| `indent` | `12.0` | Indent of the content |

<img alt="Dangerous bend" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/bend.png" width="22"> While the section is closed, the closure is not called at all. For this
reason `show` returns an `Option`: it is `Some` of whatever the closure returned,
or `None` if there was nothing to show.

## Exercise

**\[15\]** A programmer writes `total += price` inside the closure, among the labels, and obtains a total that is sometimes too small. Explain.

<details>
<summary>Answer</summary>

The arithmetic is done only when the section is open. Compute first, and display afterwards; a closure that may not be called is a poor place to keep the accounts.

</details>
