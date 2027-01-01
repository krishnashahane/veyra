<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/app.veyra.editor.png" width="112" height="112" alt="VEYRA icon: a V drawn as a vector path with three anchor points on a green tile">
</p>

<h1 align="center">VEYRA</h1>

<p align="center"><b>Design without boundaries.</b><br>
Interface design, prototyping and collaboration in a fast native app, written in Rust.</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/editor-dark.png">
    <img src="docs/images/editor-light.png" alt="The VEYRA editor with an example dashboard open: layers on the left, the canvas in the middle and properties on the right">
  </picture>
</p>

> **Status: alpha.** The editor works end to end, but it has not been checked against many real
> design files, live sessions are a preview, and there are no signed installers yet. See the
> [roadmap](ROADMAP.md).

## What it does

- **Design:** infinite canvas, frames, layers, vector networks, booleans, auto layout with wrap and
  grid, constraints, gradients, effects, masks, images and video fills.
- **Systems:** components with variants and properties, styles, variables with modes, libraries.
- **Type:** mixed styles, OpenType features, variable fonts, right-to-left text.
- **Prototype:** connections, transitions, variables and conditions, a motion timeline, and export
  as one HTML file.
- **Hand off:** measurements, annotations, and code for CSS, React, Vue, SwiftUI, Compose, Flutter
  and more.
- **Boards:** sticky notes, connectors, templates, timer and voting.
- **Work together:** live sessions on your network, privately by invite, or through your own server.
- **Automate:** every action is a command, shared by the app, the CLI, an MCP server for AI agents
  and sandboxed WebAssembly plugins.

**Opens:** `.veyra`, `.fig`, `.jam`, `.sketch`, `.xd`, `.penpot` (best effort), SVG, images, and
files saved by FigCraft. **Exports:** PNG, JPG, WebP, SVG, PDF, MP4, WebM, code and design tokens.

## Run it

You need [Rust](https://rustup.rs) 1.95 or later. On Linux, also install
`libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev`.

```sh
git clone https://github.com/krishnashahane/veyra
cd veyra
cargo run --release -p veyra                                  # the app
cargo run --release -p veyra -- examples/ridgeline-app.veyra  # with an example open
```

To embed the interface fonts instead of using system ones, clone
[craft-fonts](https://github.com/storytold/craft-fonts) next to this folder before building.

## Use it

| To | Do this |
|---|---|
| Start | Home ▸ New file, or Templates |
| Draw | `F` frame, `R` rectangle, `O` ellipse, `T` text, `P` pen |
| Lay out automatically | Select layers, `Shift+A` |
| Make a component | `Cmd/Ctrl+Alt+K` |
| Find any action | `Cmd/Ctrl+/` |
| Share | Share ▸ Local network or Private; Online needs a server in Preferences |

### Command line

```sh
cargo build --release -p veyra-cli
veyra-cli info design.veyra
veyra-cli export design.veyra -o out/ --format svg
veyra-cli run script.json --out design.veyra
veyra-cli commands                       # every command id
```

### AI agents (MCP)

```sh
veyra-cli mcp --headless --automation-read-root DIR --automation-write-root DIR
```

Files an agent names must stay inside those folders. Setup: [`docs/mcp.md`](docs/mcp.md).

### Your own collaboration server

```sh
cargo run --release -p veyra-server
```

Hosting guide: [`docs/server.md`](docs/server.md).

## Privacy

No account, no telemetry, and no default sharing server: nothing leaves your computer until you
share or join a file, connect an AI provider, or check for updates. Online sharing is encrypted in
transit, not end to end, so whoever runs the server can read the files on it.

## Develop

```sh
cargo test --workspace
cargo xtask ci          # format, lint, tests, layering and asset checks
```

Start with [`AGENTS.md`](AGENTS.md) (engineering rules) and
[`docs/architecture.md`](docs/architecture.md). Report vulnerabilities through
[`SECURITY.md`](SECURITY.md).

## License

[MIT](LICENSE). VEYRA is a modified version of the open-source FigCraft project; its copyright and
the third-party notices are in [NOTICE](NOTICE), and assets are listed in
[ATTRIBUTION.md](ATTRIBUTION.md).
