# Widgets

Each widget has a page with pictures, example code and a list of options. These
pages are also included in the API documentation (`cargo doc --open`).

See [Themes](theme.md) for how to change colors and sizes.

Add widgets to a row or column with `row.child().build(widget)`. Widgets that edit
a value take a `&mut` reference to it. `Dropdown`, `ScrollPanel` and `TextField`
also need a state object that your app stores between frames.

## Controls

### [`Button`](button.md)

Push button with a text label.

<img alt="Button in its different forms, in the light theme" src="../images/button-light.png" width="232">
<img alt="Button in its different forms, in the dark theme" src="../images/button-dark.png" width="232">

### [`Link`](link.md)

Clickable text.

<img alt="Link in its different forms, in the light theme" src="../images/link-light.png" width="390">
<img alt="Link in its different forms, in the dark theme" src="../images/link-dark.png" width="390">

### [`Checkbox`](checkbox.md)

Toggles a `bool`.

<img alt="Checkbox in its different forms, in the light theme" src="../images/checkbox-light.png" width="580">
<img alt="Checkbox in its different forms, in the dark theme" src="../images/checkbox-dark.png" width="580">

### [`Radio`](radio.md)

Selects one of a group of choices.

<img alt="Radio in its different forms, in the light theme" src="../images/radio-light.png" width="290">
<img alt="Radio in its different forms, in the dark theme" src="../images/radio-dark.png" width="290">

### [`Switch`](switch.md)

Toggles a `bool`, drawn as an on/off switch.

<img alt="Switch in its different forms, in the light theme" src="../images/switch-light.png" width="540">
<img alt="Switch in its different forms, in the dark theme" src="../images/switch-dark.png" width="540">

### [`Slider`](slider.md)

Edits a number within a range.

<img alt="Slider in its different forms, in the light theme" src="../images/slider-light.png" width="330">
<img alt="Slider in its different forms, in the dark theme" src="../images/slider-dark.png" width="330">

### [`DragValue`](drag-value.md)

Edits a number by dragging.

<img alt="DragValue in its different forms, in the light theme" src="../images/drag-value-light.png" width="448">
<img alt="DragValue in its different forms, in the dark theme" src="../images/drag-value-dark.png" width="448">

## Display

### [`Label`](label.md)

Body text, headings and captions.

<img alt="Label in its different forms, in the light theme" src="../images/label-light.png" width="260">
<img alt="Label in its different forms, in the dark theme" src="../images/label-dark.png" width="260">

### [`Separator`](separator.md)

Horizontal or vertical line.

<img alt="Separator in its different forms, in the light theme" src="../images/separator-light.png" width="300">
<img alt="Separator in its different forms, in the dark theme" src="../images/separator-dark.png" width="300">

### [`ProgressBar`](progress-bar.md)

Progress as a horizontal bar.

<img alt="ProgressBar in its different forms, in the light theme" src="../images/progress-bar-light.png" width="300">
<img alt="ProgressBar in its different forms, in the dark theme" src="../images/progress-bar-dark.png" width="300">

## Containers

### [`Panel`](panel.md)

Padded box for grouping widgets.

<img alt="Panel in its different forms, in the light theme" src="../images/panel-light.png" width="440">
<img alt="Panel in its different forms, in the dark theme" src="../images/panel-dark.png" width="440">

### [`Collapsing`](collapsing.md)

Section that can be shown or hidden.

<img alt="Collapsing in its different forms, in the light theme" src="../images/collapsing-light.png" width="460">
<img alt="Collapsing in its different forms, in the dark theme" src="../images/collapsing-dark.png" width="460">

### [`ScrollPanel`](scroll-panel.md)

Scrolling area.

<img alt="ScrollPanel in its different forms, in the light theme" src="../images/scroll-panel-light.png" width="272">
<img alt="ScrollPanel in its different forms, in the dark theme" src="../images/scroll-panel-dark.png" width="272">

### [`space` and `spring`](space.md)

Fixed and flexible gaps in a row or column.

<img alt="space and spring in its different forms, in the light theme" src="../images/space-light.png" width="432">
<img alt="space and spring in its different forms, in the dark theme" src="../images/space-dark.png" width="432">

## Selection and input

### [`Dropdown`](dropdown.md)

Selects one option from a list.

<img alt="Dropdown in its different forms, in the light theme" src="../images/dropdown-light.png" width="576">
<img alt="Dropdown in its different forms, in the dark theme" src="../images/dropdown-dark.png" width="576">

### [`TextField`](text-field.md)

Single-line or multi-line text input.

<img alt="TextField in its different forms, in the light theme" src="../images/text-field-light.png" width="464">
<img alt="TextField in its different forms, in the dark theme" src="../images/text-field-dark.png" width="464">

## Updating the pictures

Run the `screenshots` example after changing how a widget looks. It redraws all
the pictures without opening a window.

```sh
cargo run --example screenshots
```

The pictures use system fonts, so they may differ slightly between machines. If a
picture's size changes, update its `width` attribute in the Markdown to half the
width of the PNG.
