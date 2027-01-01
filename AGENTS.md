# Engineering guide

Rules for everyone who changes VEYRA, people and automated tools alike. VEYRA is an open-source,
pure-Rust (egui) design app: interface design, auto layout, components and variants, styles and
variables, prototyping and inspection. It runs natively on macOS, Windows, Linux and FreeBSD, and
in the browser via WebAssembly.

## Changing code

1. One change per pull request. Moving code and changing behaviour are separate changes.
2. Rust only: no handwritten JavaScript, Electron or web view. Prefer extending what exists over a
   new dependency; a new dependency needs a permissive licence and a reason.
3. Fix what a lint reports; don't silence it. Shipped code returns `Result`/`Option` and never
   panics. `unsafe` is forbidden in the workspace.
4. Panels change engine state only through registered commands, so the CLI, MCP and control channel
   can do everything a panel does. Colours, sizes and fonts come from theme tokens.
5. Never show partial or unsupported behaviour as success: say so in the GUI and in CLI results.
6. User-facing text goes through the translation system with English as the key.
7. Dates use `chrono`. Files are replaced atomically.
8. `veyra-cli mcp` must refuse to start without read and write roots, and refuse files outside them.
9. Keep secrets and personal details out of code, logs and fixtures. Report a vulnerability
   privately ([`SECURITY.md`](SECURITY.md)).
10. Controls work by keyboard with no trap and expose role, name and state. Text has 4.5:1
    contrast, controls 3:1, and colour is never the only signal.

## Clean room

Never copy another product's code, assets or wording, and don't read copyleft source while working
on a feature here. Feature names are our own. Every asset is original or openly licensed, and is
listed in [`ATTRIBUTION.md`](ATTRIBUTION.md) in the same change.

## Tests

- A test guards behaviour a plausible change could break. Assert relations, not chosen constants.
- A bug fix adds a test that fails without it. A crash fix adds its input to the hostile-input sweep.
- Never delete, weaken, ignore or skip a test to make a check pass, and never report a check that
  didn't run as passed.

### Layout
- `crates/*` by layer, enforced by `cargo xtask layers`: geom and color (L0), doc (L1), layout, text, pathops, plugin, collab (L2), render and format (L3), svg, pdf and vectordrawable (L4), engine (L5), ui-egui, mcp and collab-net (L6), then `apps/`. Nothing below L6 depends on egui, eframe, rfd or winit, so the UI crate is swappable.
- Commands live in `crates/engine/src/cmd/*` (`spec!(id, label, params doc, undoable, run)`). Menus, shortcuts, the Actions palette, CLI, control channel and MCP dispatch the same ids. The menu catalog is `crates/engine/src/catalog.rs` (`cargo xtask parity`). Its headless column is computed: an item is `headless: yes` only when its id is in the engine registry (`find_command`), never through a UI-layer id. A counted item with no engine command gets a `no`/`partial` mark with a `window`, `os` or `engine-gap` reach in `HEADLESS` in the same file, or shows as `unknown`. Never write `yes` there, and drop the mark when the command lands (stale marks fail the tests). A programmatic call only requests UI (`Session::request_ui`); the control channel drops dialog requests.
- Panels read engine state and act through `app.run(id, params)` or `app.set_props(ids, props)`. Colours come from `theme::Tokens`.
- Progress docs: `ROADMAP.md`, `docs/gaps.md` (ranked work list), `docs/target-app-parity.md`, `docs/architecture.md`, the `docs/*-parity.md` files and the generated `docs/parity-checklist.md`. A PR that lands a task updates the rows it touches.
- Releases: `docs/releasing.md`. Control protocol: `docs/control-protocol.md`. MCP: `docs/mcp.md`.

### Checks
For the crates you changed: `cargo fmt`, `cargo clippy -p <crate> --all-targets`,
`cargo test -p <crate>`. Repository-wide: `cargo xtask layers`, `cargo xtask assets`,
`cargo xtask docs`, `cargo xtask wasm`, `cargo xtask parity`. `cargo xtask ci` runs them together.
`cargo audit` must report no vulnerability.

### Things that are easy to break
- **File compatibility.** The container's format tag is fixed by the shared format crate, and files
  saved with the earlier extension must keep opening: use `veyra_format::is_native_extension` or
  `document_extension`, never a literal comparison.
- **No default server.** `veyra_engine::live::DEFAULT_SERVER` is empty on purpose: a build must not
  upload anyone's work to a server they didn't choose.
- The shared `craft-*` crates and the egui and winit patches are pinned Git dependencies. Keep every
  `craft-libs` crate on one `rev`.
- Fonts come from the optional `CRAFT_FONTS_DIR` build input (`.cargo/config.toml` points it at
  `../craft-fonts`). Without it, system fonts are used.
- The app icon is `assets/app-icon/veyra.svg`; `cargo xtask icon` renders every size.
