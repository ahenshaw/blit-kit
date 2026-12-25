# Using `Collapsing`

`Collapsing` is a section with a header that shows or hides its content. Your
app stores the `open` flag, and clicking the header toggles it.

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

`show` returns `Some` with what the closure returned, or `None` when the
section is closed.

## Options

| Option | Default | Effect |
|---|---|---|
| `indent` | `12.0` | Indent of the content |

## Notes

- The closure does not run while the section is closed.
