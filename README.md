# VEYRA

VEYRA is a desktop app for designing user interfaces. You draw screens on a canvas, turn repeated
parts into components, link the screens into a prototype, and export images or code. It is written in
Rust for macOS, Windows, Linux and FreeBSD, with a browser build. There is no account.

![VEYRA's app icon open in VEYRA, with its path being edited](docs/images/editing-the-icon.png)

*VEYRA's own icon, open for editing. The file is [`assets/app-icon/veyra.svg`](assets/app-icon/veyra.svg).*

It is alpha software. Keep a copy of anything you can't afford to lose.

## Install

There are no installers yet, so you build it. You need [Rust](https://rustup.rs) 1.95 or newer.

```sh
git clone https://github.com/krishnashahane/veyra
cd veyra
cargo run --release -p veyra
```

The first build takes several minutes and a few gigabytes of disk. `cargo clean` gives the space back.

On Debian or Ubuntu, install these first:

```sh
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev
```

The interface is drawn in Figtree if you clone
[craft-fonts](https://github.com/storytold/craft-fonts) next to this folder before building, and in a
fallback font otherwise.

To open one of the example files:

```sh
cargo run --release -p veyra -- examples/ridgeline-app.veyra
```

## What works

- Frames, vector editing, boolean shapes, masks, gradients and effects
- Auto layout (rows, columns, wrap, grid) and constraints
- Components with variants, shared styles, and variables with modes such as light and dark
- Prototypes with transitions, variables and conditions, and a timeline for animation
- Measurements, annotations, and generated CSS, HTML, React, Vue, Tailwind, SwiftUI, Compose and
  Flutter code
- Whiteboards with sticky notes and connectors
- Comments, version history and branches

| | Formats |
|---|---|
| Opens | `.veyra`, `.figcraft`, `.fig`, `.jam`, `.sketch`, `.xd`, `.penpot`, SVG, PNG, JPG, WebP |
| Exports | PNG, JPG, WebP, SVG, PDF, MP4, WebM, `.fig`, `.jam`, `.penpot` |

## What doesn't, yet

- Importing `.fig`, `.sketch`, `.xd` and `.penpot` files is best effort. It has been tested mostly on
  files made for the tests, not on a large set of real ones, so check the result.
- Live sessions are a preview. Anyone with a share link has the access that link gives; there are no
  user accounts or passwords.
- The canvas is drawn on the CPU, so very large files and heavy blur are slow.
- There is no spell check.
- Plugins made for Figma don't run.

[`docs/gaps.md`](docs/gaps.md) has the full list, and [`ROADMAP.md`](ROADMAP.md) the order of work.

## Shortcuts

On Windows and Linux, read <kbd>Cmd</kbd> as <kbd>Ctrl</kbd> and <kbd>Option</kbd> as <kbd>Alt</kbd>.

| Key | |
|---|---|
| <kbd>Cmd</kbd> <kbd>K</kbd> | Search every action |
| <kbd>V</kbd> <kbd>F</kbd> <kbd>R</kbd> <kbd>O</kbd> <kbd>P</kbd> <kbd>T</kbd> | Move, frame, rectangle, ellipse, pen, text |
| <kbd>Shift</kbd> <kbd>A</kbd> | Put the selection in auto layout |
| <kbd>Option</kbd> <kbd>Cmd</kbd> <kbd>K</kbd> | Make a component |
| <kbd>Shift</kbd> <kbd>Cmd</kbd> <kbd>E</kbd> | Export |

## Command line

`veyra-cli` reads, edits and exports files without opening a window.

```sh
cargo install --locked --path apps/veyra-cli

veyra-cli info examples/ridgeline-app.veyra
veyra-cli export examples/ridgeline-app.veyra -o out/ --format svg
veyra-cli run edits.json --out result.veyra
```

`edits.json` is a list of commands, the same ones the app runs:

```json
[
  {"command": "frame.create", "params": {"preset": "iPhone 16", "x": 0, "y": 0}}
]
```

`veyra-cli commands` lists them all. See [`docs/cli.md`](docs/cli.md).

It is also an MCP server, for AI tools that support the protocol. It only touches files in the folders
you name:

```sh
veyra-cli mcp --headless --automation-read-root ~/designs --automation-write-root ~/designs
```

See [`docs/mcp.md`](docs/mcp.md).

## Working with other people

**Share ▸ Local network** gives you a code that people on the same network can join with. To share over
the internet, run `veyra-server` somewhere and enter its address in Preferences. No server is set by
default. Whoever runs a server can read the files on it. [`docs/server.md`](docs/server.md) covers
hosting.

## What it connects to

VEYRA has no telemetry. When it starts, it asks GitHub whether there is a newer release. If you
installed a plugin from a server, it asks that server for updates every hour. Otherwise it goes online
only for something you set up or ask for: sharing, an AI provider, a font download.

## Working on the code

```sh
cargo test --workspace
cargo xtask ci
```

Text layout tests need the craft-fonts folder mentioned above. [`docs/architecture.md`](docs/architecture.md)
explains how the crates fit together and [`AGENTS.md`](AGENTS.md) has the rules for changes. To report a
security problem, see [`SECURITY.md`](SECURITY.md).

## License

[MIT](LICENSE). VEYRA started from [FigCraft](https://github.com/storytold/figcraft) by the ArtCraft Team,
and still uses its shared libraries. [`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md) list what
comes from where.
