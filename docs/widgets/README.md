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

## Display

### [`Label`](label.md)

Words, in three sizes.

<img alt="Label in its different forms, in the light theme" src="../images/label-light.png" width="260">
<img alt="Label in its different forms, in the dark theme" src="../images/label-dark.png" width="260">

### [`Separator`](separator.md)

A line, and nothing more.

<img alt="Separator in its different forms, in the light theme" src="../images/separator-light.png" width="300">
<img alt="Separator in its different forms, in the dark theme" src="../images/separator-dark.png" width="300">

### [`ProgressBar`](progress-bar.md)

For those who wait.

<img alt="ProgressBar in its different forms, in the light theme" src="../images/progress-bar-light.png" width="300">
<img alt="ProgressBar in its different forms, in the dark theme" src="../images/progress-bar-dark.png" width="300">

## Controls

### [`Button`](button.md)

The place to begin.

<img alt="Button in its different forms, in the light theme" src="../images/button-light.png" width="232">
<img alt="Button in its different forms, in the dark theme" src="../images/button-dark.png" width="232">

### [`Link`](link.md)

A button that has taken off its coat.

<img alt="Link in its different forms, in the light theme" src="../images/link-light.png" width="390">
<img alt="Link in its different forms, in the dark theme" src="../images/link-dark.png" width="390">

### [`Checkbox`](checkbox.md)

Yes or no, with a small box.

<img alt="Checkbox in its different forms, in the light theme" src="../images/checkbox-light.png" width="580">
<img alt="Checkbox in its different forms, in the dark theme" src="../images/checkbox-dark.png" width="580">

### [`Radio`](radio.md)

One of a few, like the stations on a car radio.

<img alt="Radio in its different forms, in the light theme" src="../images/radio-light.png" width="290">
<img alt="Radio in its different forms, in the dark theme" src="../images/radio-dark.png" width="290">

### [`Switch`](switch.md)

Yes or no, with a knob.

<img alt="Switch in its different forms, in the light theme" src="../images/switch-light.png" width="540">
<img alt="Switch in its different forms, in the dark theme" src="../images/switch-dark.png" width="540">

### [`Slider`](slider.md)

A number between two limits.

<img alt="Slider in its different forms, in the light theme" src="../images/slider-light.png" width="330">
<img alt="Slider in its different forms, in the dark theme" src="../images/slider-dark.png" width="330">

### [`DragValue`](drag-value.md)

A number with no limits, or with some.

<img alt="DragValue in its different forms, in the light theme" src="../images/drag-value-light.png" width="448">
<img alt="DragValue in its different forms, in the dark theme" src="../images/drag-value-dark.png" width="448">

## Containers

### [`Panel`](panel.md)

A box for things that belong together.

<img alt="Panel in its different forms, in the light theme" src="../images/panel-light.png" width="440">
<img alt="Panel in its different forms, in the dark theme" src="../images/panel-dark.png" width="440">

### [`Collapsing`](collapsing.md)

Things that need not be seen all the time.

<img alt="Collapsing in its different forms, in the light theme" src="../images/collapsing-light.png" width="460">
<img alt="Collapsing in its different forms, in the dark theme" src="../images/collapsing-dark.png" width="460">

### [`ScrollPanel`](scroll-panel.md)

A small window on a tall list.

<img alt="ScrollPanel in its different forms, in the light theme" src="../images/scroll-panel-light.png" width="272">
<img alt="ScrollPanel in its different forms, in the dark theme" src="../images/scroll-panel-dark.png" width="272">

### [`space` and `spring`](space.md)

Two ways of drawing nothing.

<img alt="space and spring in its different forms, in the light theme" src="../images/space-light.png" width="432">
<img alt="space and spring in its different forms, in the dark theme" src="../images/space-dark.png" width="432">

## Selection and input

### [`Dropdown`](dropdown.md)

One of many, in the space of one.

<img alt="Dropdown in its different forms, in the light theme" src="../images/dropdown-light.png" width="576">
<img alt="Dropdown in its different forms, in the dark theme" src="../images/dropdown-dark.png" width="576">

### [`TextField`](text-field.md)

Where the user replies.

<img alt="TextField in its different forms, in the light theme" src="../images/text-field-light.png" width="464">
<img alt="TextField in its different forms, in the dark theme" src="../images/text-field-dark.png" width="464">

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
