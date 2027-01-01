# Releasing VEYRA

Packages are built locally with the scripts in `packaging/` (there is no hosted release pipeline
yet). Each script prints what it signed; without a signing identity the result is unsigned.

```sh
packaging/macos/package.sh --arch aarch64      # DMG and CLI zip
packaging/linux/package.sh --formats "deb tar" # needs nfpm for deb and rpm
packaging/windows/package.ps1                  # MSI and portable zip
packaging/web/package.sh                       # static site, needs trunk
packaging/server/package.sh                    # the collaboration server
```

## VEYRA's names

| Thing | Value |
|---|---|
| Display name | VEYRA |
| Packages / binaries | `veyra` (app), `veyra-cli` (headless CLI), `veyra-web` (browser) |
| Bundle / app id | `app.veyra.editor` (CLI signing identifier `app.veyra.editor-cli`) |
| Native document | `.veyra`, MIME `application/x-veyra`, UTI `app.veyra.editor.document` |
| Also opens | `.svg`, `.png`, `.jpg`/`.jpeg`, `.sketch`, `.fig`, `.jam` ("Open with", never the default app; `.fig` and `.jam` are claimed by extension, as "Design File" / `application/x-fig-design` and `application/x-jam-board`) |
| WiX UpgradeCode | `0BFCA10F-7033-4514-A153-B4D72536DF49` (fixed forever; never reuse it in another app) |
| Linux categories | `Graphics;2DGraphics;VectorGraphics;X-Design;` (`Design` isn't a registered freedesktop category, so `desktop-file-validate` rejects it) |

## Version

The version lives only in `[workspace.package] version` in the root `Cargo.toml`:

```sh
cargo xtask version              # prints it
cargo xtask version set 0.22.0   # updates Cargo.toml and Cargo.lock
```

## The default font

New text starts in Inter (`veyra_doc::DEFAULT_FONT`). A distribution whose users mostly write a
script Inter lacks (Thai, say) can name another family with `VEYRA_DEFAULT_FONT` when building;
unset or empty means Inter. Pick a family the build embeds from craft-fonts (the web build has no
other fonts) or one its users have installed:

```sh
VEYRA_DEFAULT_FONT="Noto Sans Thai" cargo build --release -p veyra
```

Files record each text's family, so the variable only changes what new text starts in: a file
saved by one build keeps its fonts in a build with another default. Like any other family, it
renders only where it is available (embedded or installed); elsewhere the text falls back to the
faces that are. The release workflow leaves it unset.

