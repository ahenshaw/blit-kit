# Widgets

Every widget in blit-kit, with a picture, an example and its options. The same
pages are in the API documentation: run `cargo doc --open`.

[Themes](theme.md) covers the colors and sizes they share.

A widget is built in a child of a row or column. Those that edit a value take a
`&mut` to it. `Dropdown`, `ScrollPanel` and `TextField` also take a state that
your app keeps between frames.

## Display

### [`Label`](label.md)

Text: body, headings and captions.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/label-dark.png">
  <img alt="Label in its different forms" src="../images/label-light.png" width="260">
</picture>

### [`Separator`](separator.md)

A line between things.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/separator-dark.png">
  <img alt="Separator in its different forms" src="../images/separator-light.png" width="300">
</picture>

### [`ProgressBar`](progress-bar.md)

How far along something is.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/progress-bar-dark.png">
  <img alt="ProgressBar in its different forms" src="../images/progress-bar-light.png" width="300">
</picture>

## Controls

### [`Button`](button.md)

A push button.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/button-dark.png">
  <img alt="Button in its different forms" src="../images/button-light.png" width="232">
</picture>

### [`Link`](link.md)

Text that can be clicked.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/link-dark.png">
  <img alt="Link in its different forms" src="../images/link-light.png" width="390">
</picture>

### [`Checkbox`](checkbox.md)

A box to tick.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/checkbox-dark.png">
  <img alt="Checkbox in its different forms" src="../images/checkbox-light.png" width="580">
</picture>

### [`Radio`](radio.md)

One of a few choices, all visible.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/radio-dark.png">
  <img alt="Radio in its different forms" src="../images/radio-light.png" width="290">
</picture>

### [`Switch`](switch.md)

An on/off switch.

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

A number changed by dragging.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/drag-value-dark.png">
  <img alt="DragValue in its different forms" src="../images/drag-value-light.png" width="448">
</picture>

## Containers

### [`Panel`](panel.md)

A box to group things in.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/panel-dark.png">
  <img alt="Panel in its different forms" src="../images/panel-light.png" width="440">
</picture>

### [`Collapsing`](collapsing.md)

A section that folds away.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/collapsing-dark.png">
  <img alt="Collapsing in its different forms" src="../images/collapsing-light.png" width="460">
</picture>

### [`ScrollPanel`](scroll-panel.md)

A column that scrolls.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/scroll-panel-dark.png">
  <img alt="ScrollPanel in its different forms" src="../images/scroll-panel-light.png" width="272">
</picture>

### [`space` and `spring`](space.md)

Empty room in a row or column.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/space-dark.png">
  <img alt="space and spring in its different forms" src="../images/space-light.png" width="432">
</picture>

## Selection and input

### [`Dropdown`](dropdown.md)

One of a list of options.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/dropdown-dark.png">
  <img alt="Dropdown in its different forms" src="../images/dropdown-light.png" width="576">
</picture>

### [`TextField`](text-field.md)

Text on one line or several.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/text-field-dark.png">
  <img alt="TextField in its different forms" src="../images/text-field-light.png" width="464">
</picture>

## Updating the pictures

The pictures are drawn by an example, without opening a window. Run it after
changing how a widget looks:

```sh
cargo run --example screenshots
```

Text is set in the system's fonts, so pictures made on another machine may
differ slightly. If a picture changes size, update its `width` in the page that
shows it, which is half the width of the file.
