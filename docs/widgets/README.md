# The Widgets of blit-kit

These pages describe the widgets one at a time, with pictures. They may be read
in any order, though a newcomer might begin with
[buttons](button.md), since the ideas introduced there are used everywhere else.
The same pages are part of the API documentation, which you can read by saying
`cargo doc --open`.

There is essentially one rule of grammar. You have a row or a column; you ask it
for a child; you build a widget in the child:

```rust
row.child().build(widget)
```

Widgets that edit a value borrow it for a moment, with `&mut`. Three of them,
namely `Dropdown`, `ScrollPanel` and `TextField`, also need a state that your
program keeps between frames. The colors and sizes come from a
[theme](theme.md).

## How to read these pages

<img alt="Dangerous bend" src="../images/bend.png" width="22"> This sign warns of a dangerous bend in the reasoning. The paragraph beside
it may be skipped on first reading, and perhaps on the second. Two signs mean
that the road is steeper still.

There are exercises too, because it is easy to nod at an explanation and hard to
nod at a blank sheet of paper. Each has a rating in brackets: **\[00\]** can be
answered at sight, **\[10\]** should take a minute, and **\[20\]** may take a quarter
of an hour. An **M** marks an exercise that leans on mathematics. The answers are
folded up beneath the questions. Please try the exercise before unfolding one,
since an answer read too early is a pleasure lost.

## Display

### [`Label`](label.md)

Words, in three sizes.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/label-dark.png">
  <img alt="Label in its different forms" src="../images/label-light.png" width="260">
</picture>

### [`Separator`](separator.md)

A line, and nothing more.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/separator-dark.png">
  <img alt="Separator in its different forms" src="../images/separator-light.png" width="300">
</picture>

### [`ProgressBar`](progress-bar.md)

For those who wait.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/progress-bar-dark.png">
  <img alt="ProgressBar in its different forms" src="../images/progress-bar-light.png" width="300">
</picture>

## Controls

### [`Button`](button.md)

The place to begin.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/button-dark.png">
  <img alt="Button in its different forms" src="../images/button-light.png" width="232">
</picture>

### [`Link`](link.md)

A button that has taken off its coat.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/link-dark.png">
  <img alt="Link in its different forms" src="../images/link-light.png" width="390">
</picture>

### [`Checkbox`](checkbox.md)

Yes or no, with a small box.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/checkbox-dark.png">
  <img alt="Checkbox in its different forms" src="../images/checkbox-light.png" width="580">
</picture>

### [`Radio`](radio.md)

One of a few, like the stations on a car radio.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/radio-dark.png">
  <img alt="Radio in its different forms" src="../images/radio-light.png" width="290">
</picture>

### [`Switch`](switch.md)

Yes or no, with a knob.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/switch-dark.png">
  <img alt="Switch in its different forms" src="../images/switch-light.png" width="540">
</picture>

### [`Slider`](slider.md)

A number between two limits.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/slider-dark.png">
  <img alt="Slider in its different forms" src="../images/slider-light.png" width="330">
</picture>

### [`DragValue`](drag-value.md)

A number with no limits, or with some.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/drag-value-dark.png">
  <img alt="DragValue in its different forms" src="../images/drag-value-light.png" width="448">
</picture>

## Containers

### [`Panel`](panel.md)

A box for things that belong together.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/panel-dark.png">
  <img alt="Panel in its different forms" src="../images/panel-light.png" width="440">
</picture>

### [`Collapsing`](collapsing.md)

Things that need not be seen all the time.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/collapsing-dark.png">
  <img alt="Collapsing in its different forms" src="../images/collapsing-light.png" width="460">
</picture>

### [`ScrollPanel`](scroll-panel.md)

A small window on a tall list.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/scroll-panel-dark.png">
  <img alt="ScrollPanel in its different forms" src="../images/scroll-panel-light.png" width="272">
</picture>

### [`space` and `spring`](space.md)

Two ways of drawing nothing.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/space-dark.png">
  <img alt="space and spring in its different forms" src="../images/space-light.png" width="432">
</picture>

## Selection and input

### [`Dropdown`](dropdown.md)

One of many, in the space of one.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/dropdown-dark.png">
  <img alt="Dropdown in its different forms" src="../images/dropdown-light.png" width="576">
</picture>

### [`TextField`](text-field.md)

Where the user replies.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/text-field-dark.png">
  <img alt="TextField in its different forms" src="../images/text-field-light.png" width="464">
</picture>

## Updating the pictures

The pictures are drawn by a program, which does not even need to open a window.
Run it again whenever you change the way a widget looks:

```sh
cargo run --example screenshots
```

The program uses the fonts of your system, so its pictures may differ slightly
from those shown here. If a picture changes size, set its `width` in the Markdown to half the
width of the PNG file.

---

*The style of these pages is a tribute to the manuals of Donald E. Knuth, who had
no part in writing them.*
