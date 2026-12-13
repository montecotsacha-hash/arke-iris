# Iris changes

This repository is based on Arke 0.12.3. This page records the changes made for Arke Iris and
where to find them. It is a technical companion to the [README](../README.md), not an upstream
changelog.

## Palette

| Token | Dark | Light |
| --- | --- | --- |
| Frame (`ground`) | `#0a0b0f` | `#f4f2ec` |
| Paper (`surface`) | `#12141a` | `#fdfcf9` |
| Floating layer (`overlay`) | `#1e212a` | `#ffffff` |
| Accent (`signal`) | `#a78bfa` | `#5b46d9` |
| Text (`ink`) | `#e4e6ef` | `#1b1c22` |

The dark accent is a soft iris: bright enough to read on the paper, deep enough for dark text on a
fill. The light accent is a deeper iris, legible on the warm ground. The existing contrast tests
still pass.

The `Orange Arke` preset became `Iris Arke`; its color is the default. The locale strings and the
settings comments use the new name, and the first accent swatch is the iris.

## Wallpaper tint

`Tint::Wallpaper` is the default. It is selected in `crates/app/src/settings.rs` and applied in
`crates/app/src/workspace/look.rs`.

Sampling, in `crates/platform/src/windows.rs`:

1. Read the current picture with `SystemParametersInfoW(SPI_GETDESKWALLPAPER)`.
2. If that fails, read `HKCU\Control Panel\Desktop\WallPaper`.
3. Read the file and decode it by content. The current picture is `TranscodedWallpaper`, with no
   extension.
4. Downscale to 64 × 64 and split the pixels into 24 hue bins (15° each).
5. Weight each pixel by saturation × midtone. Skip near-gray and near-black pixels. The busiest
   bin wins; its weighted average is the color. If the busiest bin has less than 3% of the total
   weight, the image's neutral average is used instead.
6. Push the color away from gray (`luma + (channel − luma) × 2.2`) so the tint is visible. A
   grayscale wallpaper therefore stays gray.
7. Store the result in one atomic (`SAMPLE`), and the picture's identity (path, length and
   modification time) in another (`LAST_PICTURE`). A picture that did not change is not decoded
   again.

Application, in `crates/ui/src/theme.rs`:

- `set_tint` derives the frame, paper, Mica paper and dark-theme overlay from the sampled color.
- Each surface keeps its own OKLCH lightness. Only the hue and a capped chroma change. Text
  contrast is therefore unchanged.
- The Mica frame mix is `TINTED_FRAME_OVER_MICA` (0.78), so the material stays visible.
- `Tint::Accent` uses the chosen accent; `Tint::None` and `Tint::Paper` are unchanged.
- With no readable wallpaper, the app falls back to the accent, then to `ARKE_ACCENT`.

The sample runs on a background thread, never on the frame that draws the window: a 4K picture
takes tens of milliseconds to decode, and blocking the UI thread for it made the first frame and
the "Wallpaper" tint choice stutter. `wallpaper_color()` only reads the cached atomic.

The sample is refreshed at startup and on window activation, at most once a second, so a new
wallpaper or a slideshow's next picture is picked up without restarting Arke. `TranscodedWallpaper`
is rewritten with a new modification time, which `LAST_PICTURE` sees.

## Motion

| Surface | Token | Duration | Behavior |
| --- | --- | --- | --- |
| Window's first frame | `BASE` | 180 ms | Fade from 0 to 1, styled in place with `Cue` |
| Menus, tooltips | `MENU` | 100 ms | Fade in place, no travel |
| Active tab | `BASE` | 180 ms | Accent wash and 2 px rail draw in |
| View switcher | `BASE` | 180 ms | Accent wash under the chosen segment |
| Copied row or tile | `FLASH` | 1600 ms | Accent wash fades out |
| Existing surfaces | `BASE` / `EXIT` | 180 / 120 ms | Enter and leave, unchanged |

The window entrance is in `crates/app/src/workspace/render.rs`; the cue fields are in
`crates/app/src/workspace.rs`. It is a `Cue` styled in place, not an animation wrapper: the tree
under it is never mounted anew, so a click made during the fade keeps its release.

The tab wash and rail are in `crates/app/src/workspace/sidebar/tabs.rs`; the view switcher is in
`crates/app/src/explorer/view/context_bar.rs`. Reduced motion goes through the existing
`set_system_setting` path; when Windows "Animation effects" is off, each surface draws its final
state at once.

## Mark

- UI mask: `crates/ui/assets/icons/brand.svg`, a flat-top 16 × 16 A with a 1.6 stroke. `brand.rs` draws it
  in the signal color at 16 px in the sidebar and 56 px on the About page.
- App icon: `crates/app/assets/brand/arke.svg`, a 240 × 240 lavender gradient tile with a deep-iris A. The
  generated `arke.ico`, `arke-32.png`, `arke-96.png` and the installer wizard images come from it
  with `cargo run -p genicon`.
- The previous detailed folder mark is no longer used in the UI or the executable icon.

## Files

- `crates/ui/src/theme.rs` — palette, tint application, accent contrast.
- `crates/ui/src/motion.rs` — timings; `MENU` stays at 100 ms.
- `crates/app/src/settings.rs` — `Tint::Wallpaper` default; parsing and saving.
- `crates/app/src/workspace/look.rs` — applies the tint and the rest of the look.
- `crates/platform/src/windows.rs` — wallpaper path, background sample, dominant color and tests.
- `crates/app/src/workspace/render.rs`, `workspace.rs` — window entrance cue.
- `crates/app/src/workspace/sidebar/tabs.rs` — tab wash and rail.
- `crates/app/src/explorer/view/context_bar.rs` — view switcher wash.
- `crates/app/src/brand.rs`, `crates/ui/assets/icons/brand.svg` — UI mark.
- `crates/app/assets/brand/*`, `tools/genicon` — executable and installer icons.
- `crates/app/locales/settings.yml` — `tint.wallpaper`, `accent.arke` = "Iris Arke".

## Updates

This build does not check for updates: `release.toml` has an empty `repo`, so `build.rs` bakes an
empty `ARKE_RELEASES_REPO` into the exe. Upstream Arke verifies every update with a minisign key
that this fork does not have. Pointing the update check here would either fail verification or,
if it pointed at upstream, offer an official Arke that would replace this build. Downloads are
manual, from this repository's releases page.

## Compatibility

- Base: Arke 0.12.3, commit `588f330`.
- No new dependencies; the sampler uses the `image` crate Arke already ships.
- The changes are concentrated in the theme, motion, settings, platform and brand files. Upstream
  updates may conflict there; re-apply the same intent rather than copying blindly.
- The app keeps its internal name `arke` and its executable `arke.exe`. Only the presentation and
  documentation use "Arke Iris".
