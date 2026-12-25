# `Collapsing`

`Collapsing` is a section with a header that shows or hides its content. Your
app stores the `open` flag, and clicking the header toggles it.

<img alt="A closed section, and the same section open with two checkboxes in it, in the light theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/collapsing-light.png" width="460">
<img alt="A closed section, and the same section open with two checkboxes in it, in the dark theme" src="https://raw.githubusercontent.com/ahenshaw/blit-kit/main/docs/images/collapsing-dark.png" width="460">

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

The closure does not run while the section is closed.
