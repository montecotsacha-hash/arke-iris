<p align="center">
  <img src="docs/screenshots/mark.png" width="88" alt="The Arke Iris mark: a lavender gradient rounded square with a deep-iris A">
</p>

<h1 align="center">Arke Iris</h1>

<p align="center">
  <b>An unofficial Arke with an iris palette, a wallpaper-adaptive tint, fluid motion and a quieter mark.</b><br>
  Based on <a href="https://github.com/Koimsurai/Arke">Arke 0.12.3</a> · Windows 10 and 11 · Rust and GPUI
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-GPUI-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Rust and GPUI">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="AGPL-3.0">
  <img src="https://img.shields.io/badge/status-unofficial-0a0b0f?style=flat-square&amp;labelColor=0a0b0f&amp;color=a78bfa" alt="Unofficial build">
</p>

<p align="center"><b>English</b> · <a href="README.fr.md">Français</a></p>

<p align="center">
  <img src="docs/screenshots/hero.png" alt="Arke Iris showing the Captures folder, a selected image and the preview pane">
</p>

> [!IMPORTANT]
> **This is an unofficial customization, not an official Arke release.** The engine, the Windows integration and most of the interface are the work of [Koimsurai](https://github.com/Koimsurai) and Arke's contributors. For normal use, downloads and support, use the [upstream project](https://github.com/Koimsurai/Arke). This build is not affiliated with or endorsed by the upstream authors.

## Download

| Build | File | Notes |
| --- | --- | --- |
| **Installer** (recommended) | [arke-setup.exe](https://github.com/montecotsacha-hash/arke-iris/releases/latest/download/arke-setup.exe) | Windows 10 or 11, x64. Installs for the current user; no administrator approval needed. |
| **Portable** | [arke.exe](https://github.com/montecotsacha-hash/arke-iris/releases/latest/download/arke.exe) | No installation. Run the file from any folder. |

All releases: [releases page](https://github.com/montecotsacha-hash/arke-iris/releases). Each file has a `.sha256` checksum beside it.

The build is not code-signed, so Windows SmartScreen may show a warning the first time. Choose **More info**, then **Run anyway**. The build does not check for updates; download a newer release when one is published.

## What this build changes

| Change | What it does |
| --- | --- |
| **Iris palette** | A midnight canvas, a lavender accent and soft layered surfaces, in the dark and light themes. |
| **Wallpaper tint** | The frame, paper, floating layers and Mica frame take the dominant hue of the desktop wallpaper. The tint is the default; the accent is the fallback. Text contrast is preserved. |
| **Motion** | The window fades in, menus enter softly, tabs wash and draw their accent rail, and the view switcher confirms a new choice. Windows' "Animation effects" setting is respected. |
| **A quieter mark** | A flat-top A replaces the detailed folder logo. The mark follows the accent, and the taskbar icon is a lavender gradient tile with a deep-iris A. |

## At a glance

| Detail | Value |
| --- | --- |
| **Base** | Arke 0.12.3 |
| **Platform** | Windows 10 and 11 |
| **Stack** | Rust, GPUI, DirectX |
| **License** | AGPL-3.0 |
| **Status** | Unofficial personal build |

## Appearance

<p align="center">
  <img src="docs/screenshots/appearance.png" width="880" alt="Arke Iris Appearance settings with the iris accent and the wallpaper tint">
  <br>
  <sub>The iris accent and the wallpaper tint are the defaults. The frame follows the wallpaper's hue.</sub>
</p>

The wallpaper is sampled on a background thread, so no frame waits for the picture to decode. The sampler reads the current picture through Windows, decodes it by content (the current file is `TranscodedWallpaper`, with no extension), keeps a small copy and picks the busiest colorful hue, weighted by saturation and midtones. The app then applies that hue at each surface's own lightness, with a capped chroma (OKLCH), so text keeps its contrast. The sample is refreshed at startup and when Windows reports a new wallpaper, so the tint follows the desktop without a restart.

The current wallpaper of the machine used for these screenshots is black, so the screenshots show a neutral frame. A colorful wallpaper tints the frame, the paper and the Mica frame with its dominant hue; in the dark theme, menus and tooltips take the hue as well.

More detail: [`docs/iris-changes.md`](docs/iris-changes.md).

## Design notes

- **Surfaces.** `#0a0b0f` for the window frame, `#12141a` for the paper and `#1e212a` for floating layers.
- **Accent.** Iris `#a78bfa` in the dark theme and `#5b46d9` in the light theme. Selection, focus, tabs and primary actions use it.
- **Motion.** 180 ms for a surface entering or moving, 100 ms for a menu, 1600 ms for a copy flash. The window entrance is styled in place with a `Cue`, so it never remounts the tree under it.
- **Mark.** A flat-top A with a 1.6-unit stroke. It is drawn as a one-color mask and tinted with the accent. The executable icon is generated from the same shape.
- **No new dependencies.** The tint uses the `image` crate that Arke already ships.

## Build from source

**Requirements**

- Windows 10 or 11
- Rust (the repository pins its toolchain in `rust-toolchain.toml`)
- Visual Studio Build Tools with **Desktop development with C++** and a Windows 10/11 SDK

```bash
cargo build --bin arke
cargo run --bin arke
```

The first build takes a few minutes. The debug executable is `target\debug\arke.exe`.

## Status

Arke Iris 0.12.3 is available as an x64 installer and a portable exe on the [releases page](https://github.com/montecotsacha-hash/arke-iris/releases). The source in this repository matches that release. It is an unsigned personal build, so Windows may warn on first run, and it does not check for updates. The official installers and portable builds are on the [upstream releases page](https://github.com/Koimsurai/Arke/releases).

## Credits

- **Arke** by [Koimsurai](https://github.com/Koimsurai) and its contributors. The engine, the Windows integration, the original design and most of the interface are theirs.
- **GPUI** by [Zed Industries](https://zed.dev), the GPU UI framework Arke is built on.
- The other translated READMEs in this repository are from upstream Arke.

The changes in this repository are the palette, the wallpaper tint, the motion timings and the mark, plus this documentation and screenshots.

## License

Arke Iris is distributed under the **GNU Affero General Public License, version 3 only**. See [`LICENSE`](LICENSE) and keep [`NOTICE`](NOTICE) with any copy.

If you distribute a modified build, the AGPL requires you to publish its source under the same license and to state that you changed it. This repository is the source for the build shown here.
