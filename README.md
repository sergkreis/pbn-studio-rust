# PBN Studio Rust · Мастерская раскрасок

[Русский](README.ru.md) · [Windows download](../../releases/latest) · [Contributor guide](CONTRIBUTING.md)

Turn a color image into a paint-by-numbers sheet, color key and palette, entirely on a Windows PC. No account, Python installation or remote conversion service. This is the independent native Rust edition, not an update to the [earlier desktop application](https://github.com/sergkreis/pbn-studio).

![Synthetic harbor: input and actual exported scheme](examples/comparison.png)

## Run
Extract the Windows x64 release ZIP and open `PBN-Studio-Rust.exe`. The Russian interface lets you select an image, palette size and physical height, preview and export. Start with `scheme.pdf` for the sheet and `palette.pdf` for the symbols. `answer.pdf` shows the colored result. SVG versions are editable. Small regions may not fit a readable label: consult `zoom-key.svg`, `detail-key.csv` and, when present, `details.pdf`. A successful export is not a guarantee of print readiness.

## Build and try the example
Windows x64, stable Rust MSVC and Visual Studio C++ Build Tools with Windows SDK. No external Cargo dependencies.

```powershell
cargo test --locked --offline
cargo build --release --locked --offline
.\target\release\pbn-studio.exe --convert examples/harbor.png demo-output
```
The output directory must **not** exist. CLI defaults: 24 colors, 270 mm height. Use the GUI for other settings. The example is original geometric artwork, not a benchmark for complex illustrations.

## How it works
`engine.rs` quantizes RGB colors, filters noise, finds eight-connected regions and places symbols. `smooth.rs` rounds staircase contours with cubic Bézier segments shared by the preview and vector exporters. Regions are preserved by default. In Scheme view you can optionally merge tiny zones by physical area or enable short external callouts. Press Recalculate to apply either setting. `export.rs` writes PDF, SVG and the detail key; `gui.rs` hosts the Win32 interface.

GPL-3.0-only; see [LICENSE](LICENSE). Using the application does not relicense your artwork.
