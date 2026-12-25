# Widgets

Each widget has a page with pictures, example code and a list of options. These
pages are also included in the API documentation (`cargo doc --open`).

See [Themes](theme.md) for how to change colors and sizes.

Add widgets to a row or column with `row.child().build(widget)`. Widgets that edit
a value take a `&mut` reference to it. `Dropdown`, `ScrollPanel` and `TextField`
also need a state object that your app stores between frames.

## Display

### [`Label`](label.md)

Body text, headings and captions.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/label-dark.png">
  <img alt="Label in its different forms" src="../images/label-light.png" width="260">
</picture>

### [`Separator`](separator.md)

Horizontal or vertical line.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/separator-dark.png">
  <img alt="Separator in its different forms" src="../images/separator-light.png" width="300">
</picture>

### [`ProgressBar`](progress-bar.md)

Progress as a horizontal bar.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/progress-bar-dark.png">
  <img alt="ProgressBar in its different forms" src="../images/progress-bar-light.png" width="300">
</picture>

## Controls

### [`Button`](button.md)

Push button with a text label.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/button-dark.png">
  <img alt="Button in its different forms" src="../images/button-light.png" width="232">
</picture>

### [`Link`](link.md)

Clickable text.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/link-dark.png">
  <img alt="Link in its different forms" src="../images/link-light.png" width="390">
</picture>

### [`Checkbox`](checkbox.md)

Toggles a `bool`.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/checkbox-dark.png">
  <img alt="Checkbox in its different forms" src="../images/checkbox-light.png" width="580">
</picture>

### [`Radio`](radio.md)

Selects one of a group of choices.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/radio-dark.png">
  <img alt="Radio in its different forms" src="../images/radio-light.png" width="290">
</picture>

### [`Switch`](switch.md)

Toggles a `bool`, drawn as an on/off switch.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/switch-dark.png">
  <img alt="Switch in its different forms" src="../images/switch-light.png" width="540">
</picture>

### [`Slider`](slider.md)

Edits a number within a range.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/slider-dark.png">
  <img alt="Slider in its different forms" src="../images/slider-light.png" width="330">
</picture>

### [`DragValue`](drag-value.md)

Edits a number by dragging.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/drag-value-dark.png">
  <img alt="DragValue in its different forms" src="../images/drag-value-light.png" width="448">
</picture>

## Containers

### [`Panel`](panel.md)

Padded box for grouping widgets.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/panel-dark.png">
  <img alt="Panel in its different forms" src="../images/panel-light.png" width="440">
</picture>

### [`Collapsing`](collapsing.md)

Section that can be shown or hidden.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/collapsing-dark.png">
  <img alt="Collapsing in its different forms" src="../images/collapsing-light.png" width="460">
</picture>

### [`ScrollPanel`](scroll-panel.md)

Scrolling area.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/scroll-panel-dark.png">
  <img alt="ScrollPanel in its different forms" src="../images/scroll-panel-light.png" width="272">
</picture>

### [`space` and `spring`](space.md)

Fixed and flexible gaps in a row or column.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/space-dark.png">
  <img alt="space and spring in its different forms" src="../images/space-light.png" width="432">
</picture>

## Selection and input

### [`Dropdown`](dropdown.md)

Selects one option from a list.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/dropdown-dark.png">
  <img alt="Dropdown in its different forms" src="../images/dropdown-light.png" width="576">
</picture>

### [`TextField`](text-field.md)

Single-line or multi-line text input.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/text-field-dark.png">
  <img alt="TextField in its different forms" src="../images/text-field-light.png" width="464">
</picture>

## Updating the pictures

Run the `screenshots` example after changing how a widget looks. It redraws all
the pictures without opening a window.

```sh
cargo run --example screenshots
```

The pictures use system fonts, so they may differ slightly between machines. If a
picture's size changes, update its `width` attribute in the Markdown to half the
width of the PNG.
