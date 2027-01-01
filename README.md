# VEYRA

VEYRA is a free app for designing apps and websites. You draw the screens, link them together so you
can click through them, and export them as pictures or code.

It runs on your own computer. You don't need an account.

![A poster open in VEYRA: the word EARTH above the real photo of Earth, and RISE coming up from behind the Moon](docs/images/earthrise-poster.png)

*A poster made in VEYRA. You can open it yourself: [`examples/earthrise.veyra`](examples/earthrise.veyra).
Photo: William Anders / NASA, 1968.*

**VEYRA is still in early testing (alpha).** Some things are missing or may break, so keep a copy of any
work you care about.

[Install](#install) · [Make your first design](#make-your-first-design) ·
[What it can do](#what-it-can-do) · [What it can't do yet](#what-it-cant-do-yet) ·
[Work with others](#work-with-others) · [For developers](#for-developers)

## Install

There is no ready-made installer yet, so you build the app yourself. It takes three steps.

1. Install [Rust](https://rustup.rs), version 1.95 or newer, and [Git](https://git-scm.com).
2. **Only on Ubuntu or Debian Linux**, also run:

   ```sh
   sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev
   ```

3. Open a terminal and run:

   ```sh
   git clone https://github.com/krishnashahane/veyra
   cd veyra
   cargo run --release -p veyra
   ```

The first start is slow because your computer has to build the whole app, which also uses several
gigabytes of disk space. After that it starts quickly. To get the space back, run `cargo clean`. The
next start will then be slow again.

To look around a finished design, open the poster above, or any other file in `examples/`:

```sh
cargo run --release -p veyra -- examples/earthrise.veyra
```

## Make your first design

You'll make a button that you can use again and again. On Windows and Linux, press <kbd>Ctrl</kbd>
instead of <kbd>Cmd</kbd>, and <kbd>Alt</kbd> instead of <kbd>Option</kbd>.

1. On the Home screen, choose **New design file**.
2. Press <kbd>T</kbd>, click the empty page and type `Continue`. Press <kbd>Esc</kbd> when you're done.
3. Press <kbd>Shift</kbd> <kbd>A</kbd>. This puts a box around the text that grows and shrinks to fit it.
4. In the panel on the right, click **+** next to **Fill** to give the box a colour.
5. Press <kbd>Option</kbd> <kbd>Cmd</kbd> <kbd>K</kbd>. Your button is now a *component*: an original you
   can make copies of. Find it under **Assets** on the left and drag copies onto the page. When you
   change the original, the copies change too.
6. Press <kbd>Cmd</kbd> <kbd>S</kbd> to save.

### Useful keys

| Press | To |
|---|---|
| <kbd>Cmd</kbd> <kbd>K</kbd> | Search for anything the app can do |
| <kbd>V</kbd> | Select and move things |
| <kbd>F</kbd> | Draw a frame, which is a screen or a box that holds other things |
| <kbd>R</kbd> or <kbd>O</kbd> | Draw a rectangle or a circle |
| <kbd>P</kbd> | Draw your own shape with the pen |
| <kbd>T</kbd> | Add text |
| <kbd>Shift</kbd> <kbd>1</kbd> | See the whole page |
| <kbd>Option</kbd> <kbd>Cmd</kbd> <kbd>Enter</kbd> | Play your design and click through it |
| <kbd>Shift</kbd> <kbd>Cmd</kbd> <kbd>E</kbd> | Export |
| <kbd>Cmd</kbd> <kbd>Z</kbd> | Undo |

## What it can do

- **Draw** screens, icons and pictures.
- **Arrange things for you**, so spacing stays even when text or sizes change.
- **Reuse parts** such as buttons, colours and text styles. Change one in a single place and it changes
  everywhere.
- **Switch looks**, for example between light and dark.
- **Link screens together** and add movement, to try an app before anyone builds it.
- **Give developers what they need:** sizes, notes and starter code for websites, iPhone, Android and
  Flutter.
- **Plan on a whiteboard** with sticky notes and arrows.
- **Keep older versions**, so you can go back.
- **Add plugins**, which are small extra tools. They can only do what they ask permission for.
  [More about plugins](docs/plugins.md)
- **Use an AI helper** if you want one. It can edit your design when you ask. You connect it to an AI
  service or to a model on your own computer.

### Files

| | |
|---|---|
| **Opens** | VEYRA, FigCraft, Figma (`.fig`, `.jam`), Sketch, Adobe XD and Penpot files; SVG, PNG, JPG and WebP pictures |
| **Exports** | PNG, JPG, WebP, SVG, PDF, MP4 and WebM video, Penpot, and Figma files (experimental) |

If the app crashes, it brings back your unsaved files the next time you open it.

## What it can't do yet

- **Files from other apps may not look exactly right.** Check them after you open them.
- **Working together live is still being tested.** There are no user accounts or passwords, so anyone who
  has your link can use it.
- **Very large designs can be slow.**
- **There is no spell check.**
- **Figma plugins don't work.**
- **Most translations haven't been checked by a native speaker.** English is the most reliable.
- **The browser version can't open Sketch or Penpot files.**

[See every known gap](docs/gaps.md) or [what's planned](ROADMAP.md).

## Work with others

**On the same network:** choose **Share**, then **Local network**. VEYRA gives you a code. Other people
type it into their VEYRA under **Share ▸ Join with a code**. It works while your app stays open.

**Over the internet:** someone has to run the VEYRA server, a separate program that is also in this
project. Put its address in your Preferences. Whoever runs the server can read the files on it.
[How to set up a server](docs/server.md)

## Privacy

VEYRA doesn't track you. It goes online by itself for only two things:

- When it starts, it asks GitHub if there is a newer version.
- If you installed a plugin from a server, it asks that server for updates every hour.

Anything else happens only if you set it up or ask for it, such as sharing a file, using the AI helper or
downloading a font.

## For developers

### Use it from the terminal

`veyra-cli` opens, changes and exports designs without showing a window.

```sh
cargo install --locked --path apps/veyra-cli

veyra-cli info examples/ridgeline-app.veyra                          # what's in a file
veyra-cli export examples/ridgeline-app.veyra -o out/ --format svg   # save its screens as SVG
```

It can also run a list of steps. This one makes the same button as above. Save it as `button.json`:

```json
[
  {"command": "text.create", "as": "label", "params": {"text": "Continue", "x": 0, "y": 0}},
  {"command": "layout.add", "params": {"ids": [{"$ref": "label"}]}},
  {"command": "component.create"}
]
```

```sh
veyra-cli run button.json --out button.veyra
```

`veyra-cli commands` lists every step you can use. [Full guide](docs/cli.md)

### Connect an AI tool

AI tools that support MCP, a common way to connect AI to other apps, can use VEYRA too. They can only
reach the folders you name:

```sh
veyra-cli mcp --headless --automation-read-root ~/designs --automation-write-root ~/designs
```

[Setup guide](docs/mcp.md)

### Change the code

VEYRA is written in Rust. Test your changes with:

```sh
cargo test --workspace   # run the tests
cargo xtask ci           # run every check
```

Before running the tests, download [craft-fonts](https://github.com/storytold/craft-fonts) into the folder
that holds `veyra`, so the two sit side by side. Some tests measure text and need those fonts. The app also
looks better when it is built with them.

| Folder | What's inside |
|---|---|
| `apps/` | The desktop app, the terminal tool, the server and the browser version |
| `crates/` | The parts they are built from, such as drawing, text and file formats |
| `plugins/` | Example plugins and the kit for making your own |
| `packaging/` | Scripts for making installers |
| `docs/` | Guides and technical notes |

Start with [how the code fits together](docs/architecture.md) and [the rules for changes](AGENTS.md).

**Found a bug?** [Tell us here](https://github.com/krishnashahane/veyra/issues).
**Found a security problem?** Please report it privately: [how to do that](SECURITY.md).

## License

VEYRA is free to use, change and share under the [MIT license](LICENSE).

It is based on [FigCraft](https://github.com/storytold/figcraft) by the ArtCraft Team and still uses some of
its parts. Credits are in [NOTICE](NOTICE) and [ATTRIBUTION.md](ATTRIBUTION.md).
