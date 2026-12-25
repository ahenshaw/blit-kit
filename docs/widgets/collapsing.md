# Using `Collapsing`

`Collapsing` is a section that folds away. Clicking its header flips `open`, a
`bool` that your app keeps.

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
| `indent` | `12.0` | How far the content is set in from the header |

## Notes

- The closure does not run while the section is closed, so its widgets are not
  built and cost nothing.
