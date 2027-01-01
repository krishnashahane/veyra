# VEYRA app icon

A **V drawn as a vector path**: two straight segments joined at three anchor points, the way the
pen tool shows a path you can still edit.

## Palette

| Colour | Hex | Used for |
|---|---|---|
| Ink | `#0b0b0c` | the path and the outline of its anchors |
| Paper | `#efe9dc` | the anchors |
| VEYRA green (app colour) | `#02da96` | the field |

## Geometry

A 512-unit tile (`viewBox="0 0 512 512"`), rounded square with `rx=112`, no border. The macOS
renders pad it onto Apple's 824/1024 icon grid; Windows and Linux use the tile edge to edge, with
its rounded corners. `Icon::Logo` (`crates/ui-egui/src/icons/draw.rs`) draws the same mark in code.

## Provenance

Original geometry written by hand as SVG for VEYRA. License: see `LICENSE.txt`.

## Files

- `veyra.svg`: canonical master. `veyra-small.svg`: the same drawing.
- `veyra-<size>.png` (16–1024): renders on the macOS grid; `packaging/macos/package.sh` builds the
  `.icns` from them.
- `veyra.ico`: Windows icon, 16–256 px, embedded in the `.exe` by `apps/veyra/build.rs`.
- `hicolor/<size>/apps/app.veyra.editor.png` (16–512) and `hicolor/scalable/...svg`: Linux icon
  theme; the 256 px one is also the runtime window icon off macOS.

## Regenerate

Edit `veyra.svg`, then run `cargo xtask icon`. It needs `resvg` (`cargo install resvg`).

## Nightly icons

The Nightly build ships the same mark on a deeper field (`#019668`), so the two icons are told
apart at 16 px. `veyra-nightly*` and `nightly-provenance.json` are generated from
`veyra-1024.png` by `python3 packaging/nightly-icons.py`; `--check` reports whether the committed
files still match, and `packaging/nightly-icon-tests.py` checks them.
