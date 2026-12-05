# MutPaint

A manga and comic drawing editor for Linux, written in Rust with GTK 4 and Cairo.

> Work in progress — early development stage.

## Features

- Open images (PNG, JPEG and other pixbuf formats)
- Pan, zoom and rotate the canvas
- Brush tool

## Dependencies

You need the GTK 4 development packages for your distro:

- **Debian/Ubuntu:** `sudo apt install libgtk-4-dev`
- **Fedora:** `sudo dnf install gtk4-devel`
- **Arch Linux:** `sudo pacman -S gtk4 base-devel`

## Build

```sh
cargo build --release
```

## Run

```sh
cargo run
# or
./target/release/mut_paint
```

## Controls

| Action | Shortcut |
|---|---|
| Open image | <kbd>Ctrl</kbd>+<kbd>O</kbd> |
| Quit | <kbd>Ctrl</kbd>+<kbd>Q</kbd> |
| Zoom in | <kbd>Ctrl</kbd>+<kbd>+</kbd> |
| Zoom out | <kbd>Ctrl</kbd>+<kbd>-</kbd> |
| Pan tool | <kbd>Space</kbd> |
| Brush tool | <kbd>Ctrl</kbd>+<kbd>B</kbd> |

Mouse wheel over the canvas zooms. Drag with the Pan tool to move the canvas.
Rotate left/right is available on the toolbar.

## Screenshot

_Add a screenshot here._

## License

[GPL-3.0-or-later](LICENSE)
