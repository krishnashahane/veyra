# Attribution

Every asset bundled in this repository (images, icons, fonts, data files) is listed here with its
author, source and licence. `cargo xtask assets` fails if a file under `assets/`, or `docs/images/` is missing from this list.

VEYRA's user-interface icons are drawn in code (`crates/ui-egui/src/icons.rs`): original work,
MIT. The optional libraries below are for use in documents.

## Assets in this repository

| Path | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `assets/app-icon/` (all files: `veyra.svg`, `veyra-small.svg`, `veyra-*.png`, `veyra.ico`, `hicolor/`) | VEYRA contributors | Original geometry written as SVG, see [`assets/app-icon/README.md`](assets/app-icon/README.md); derived files rendered by `cargo xtask icon` | MIT | VEYRA app icon (a V as a vector path with anchor points) |
| `docs/images/` (all screenshots and exports: `earthrise-poster.png`, `art-*.png`) | VEYRA contributors | A screenshot of VEYRA with `examples/earthrise.veyra` open, and PNG exports of the demo documents by VEYRA's renderer | MIT | `earthrise-poster.png` shows the NASA photograph listed under `examples/earthrise.veyra`; no other third-party artwork |
| `assets/libraries/` (`ui-kit.json`, `ui-kit.veyra`) | VEYRA contributors | Original work: the built-in UI kit library, made in VEYRA by running the command script `ui-kit.json` with `veyra-cli run` (see [`assets/libraries/README.md`](assets/libraries/README.md)); invented copy, shapes and colours, no images, no embedded fonts, no third-party kit | MIT | Text names Inter (OFL, from craft-fonts or the system); the font itself is not embedded |
| `examples/earthrise.veyra` | VEYRA contributors; photograph by William Anders / NASA | Poster made through VEYRA's command API around the photograph [AS08-14-2383](https://images.nasa.gov/details/as08-14-2383) (Apollo 8, 24 December 1968), scaled to 2000 px | Layout: MIT. Photograph: NASA image, not copyrighted in the United States ([NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/)) | NASA does not endorse VEYRA. Text uses Inter (OFL, from craft-fonts or the system) |
| `examples/*.veyra` (the others) | VEYRA contributors | Synthetic demo documents built through VEYRA's command API; invented copy, shapes and vectors drawn from scratch, no images or embedded fonts | MIT | Text uses Inter (OFL, from craft-fonts or the system); no third-party artwork |

## Translations

| Language | Catalog | Notes |
|---|---|---|
| Japanese (`ja`) | `crates/ui-egui/locales/ja.toml` | Machine-drafted, then completed with AI assistance; native-speaker review still pending; stays a draft until a maintainer approves it. Written clean-room from the English catalog's meaning. |
| Polish (`pl`) | `crates/ui-egui/locales/pl.toml` | 51 motion, video export and playback entries by @wojko6 with OpenAI ChatGPT; AI-assisted, clean-room from the English source; reviewed by the contributor, a native Polish speaker, for these additions. |
| Persian (`fa`) | `crates/ui-egui/locales/fa.toml` | Machine-drafted with AI assistance from VEYRA's English catalog and engine command labels; written clean-room, no proprietary localisation consulted; native-speaker review and maintainer approval pending. |

## Icon libraries downloaded on request

| Path | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `VEYRA/Icons/hugeicons/` (app data) | Hugeicons | [Hugeicons Free, Stroke Rounded](https://github.com/hugeicons/hugeicons/tree/main/packages/core-free-icons), [@hugeicons/core-free-icons 4.5.0](https://registry.npmjs.org/@hugeicons/core-free-icons/-/core-free-icons-4.5.0.tgz) | MIT, copyright (c) 2025 Hugeicons, full text in `NOTICE` | On request, VEYRA verifies the archive, converts the icon data to SVG and keeps `LICENSE.md` as `LICENSE` beside the icons. No icons are bundled. |
| `VEYRA/Icons/tabler/` (app data) | Paweł Kuna | [Tabler Icons](https://github.com/tabler/tabler-icons), [@tabler/icons 3.62.0](https://registry.npmjs.org/@tabler/icons/-/icons-3.62.0.tgz) | MIT, full text in `NOTICE` | On request, VEYRA verifies the archive, stores the SVGs with their licence and substitutes the chosen colour for `currentColor` when reading an icon. |
| `VEYRA/Icons/lucide/` (app data) | Lucide Icons and Contributors, Cole Bemis | [Lucide](https://github.com/lucide-icons/lucide), [lucide-static 1.96.0](https://registry.npmjs.org/lucide-static/-/lucide-static-1.96.0.tgz) | ISC, MIT, full text in `NOTICE` | On request, VEYRA verifies the archive, stores the SVGs with their licence and substitutes the chosen colour for `currentColor` when reading an icon. |
| `crates/engine/src/icons_tests.rs` (pack mapping test) | VEYRA contributors | The existing synthetic `SQUARE` packed by `tgz` under invented file names | MIT | No third-party geometry |
| `crates/engine/src/icons_tests.rs` (`MARK`) | VEYRA contributors | Original synthetic path and circle in the package's data format, packed by `tgz` in the test | MIT | No third-party geometry |

## Fonts (build input, not in this repository)

Release builds embed fonts from the optional craft-fonts build input
([storytold/craft-fonts](https://github.com/storytold/craft-fonts), `CRAFT_FONTS_DIR`). Its own
`ATTRIBUTION.md` and licence files are authoritative; the packages ship each font's licence.

| Family | Licence | Upstream |
|---|---|---|
| Figtree (the interface font) | SIL Open Font License 1.1 | https://github.com/erikdkennedy/figtree |
| Inter | SIL Open Font License 1.1 | https://github.com/rsms/inter |
| Archivo | SIL Open Font License 1.1 | [Google Fonts / Archivo](https://github.com/google/fonts/tree/6c70c829f09ea345d3590406693220ea35c6553f/ofl/archivo) |
| Roboto, Montserrat, Lato, Open Sans, Poppins, Nunito Sans, Merriweather, Playfair Display, Carlito, Caladea | SIL Open Font License 1.1 | Google Fonts / upstream repositories (see craft-fonts) |
| Liberation Sans, Serif, Mono | SIL Open Font License 1.1 | https://github.com/liberationfonts |
| BIZ UDPGothic, BIZ UDMincho, Shippori Mincho, Noto Sans Arabic, Noto Sans Georgian | SIL Open Font License 1.1 | Google Fonts (see craft-fonts) |
| Noto Sans Thai, Lao, Hebrew, Devanagari, Bengali, Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada, Malayalam (script fallbacks) | SIL Open Font License 1.1 | Google Fonts / notofonts (see craft-fonts) |

The central catalog also contains Adobe-authored Source Sans 3 and Source Serif 4.
VEYRA filters both families from every build in accordance with its asset policy.

egui's default fonts (compiled into the `egui`/`epaint` crates) keep their own licences (OFL / Apache-2.0 / Ubuntu Font Licence); see those crates.

## FreeBSD package dependencies (not bundled)

The FreeBSD `.pkg` declares these system packages as dependencies in
[`packaging/freebsd/runtime-deps`](packaging/freebsd/runtime-deps). `pkg` installs them from the
FreeBSD package repository; no file of theirs is in this repository or in the package. Licences
are as the FreeBSD ports declare them.

| Package | Licence | FreeBSD port | Use |
|---|---|---|---|
| `fontconfig` | MIT | `x11-fonts/fontconfig` | System font lookup (fontique) |
| `libX11`, `libXcursor`, `libXi` | MIT | `x11/libX11`, `x11/libXcursor`, `x11/libXi` | X11 windowing and input (winit) |
| `libxkbcommon` | MIT | `x11/libxkbcommon` | Keyboard layouts (winit) |
| `wayland` | MIT | `graphics/wayland` | Wayland windowing (winit) |
| `vulkan-loader` | Apache-2.0 | `graphics/vulkan-loader` | Vulkan rendering (wgpu) |
| `libglvnd` | MIT AND Apache-2.0 | `graphics/libglvnd` | `libEGL.so.1` and `libGL.so.1` for the OpenGL fallback |
| `mesa-libs`, `mesa-dri` | MIT | `graphics/mesa-libs`, `graphics/mesa-dri` | EGL implementation and GPU drivers |

## egui dependency font icons

| Asset | Author | Source | Licence | Use |
|---|---|---|---|---|
| `epaint_default_fonts::EGUI_ICONS`, `epaint_default_fonts::EMOJI_ICON` (dependency font inputs) | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [emoji-icon-font](https://github.com/jslegers/emoji-icon-font) | MIT (Copyright (c) 2014 John Slegers; full upstream text in `NOTICE`) | egui-icons.ttf is the five-glyph subset, included by default_fonts independently of monochrome_emoji_fonts; emoji-icon-font.ttf is the full monochrome fallback. Dependency assets unmodified here; no font file copied into this repository. |

## Arabic interface catalog

| Path | Contributor | Source | Licence | Review |
|---|---|---|---|---|
| `crates/ui-egui/locales/ar.toml` | @hussain-hz with OpenAI Codex (AI-assisted) | Original Arabic wording from VEYRA's English catalog and engine command labels; no proprietary localisation consulted | MIT | Draft; native-speaker review and maintainer approval pending |

## Code adapted from other projects

| Path | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `crates/collab-net/src/portmap.rs`, `crates/collab-net/src/portmap/search.rs`, `crates/collab-net/src/portmap/text.rs` | @Jeremy8776 | Adapted from `veil-portmap`, the author's own code in the Veil project, which maps UDP ports for calls; changed here to map one TCP port for a private session | MIT, offered here by its author under VEYRA's licence | The author owns the original and contributed this adaptation; no third-party code |
