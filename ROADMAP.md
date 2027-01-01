# Roadmap

VEYRA is in **alpha**. The editor works end to end; the list below is what stands between it and a
beta. The detailed, ranked list of shortfalls is [`docs/gaps.md`](docs/gaps.md), and the
area-by-area status is in the `docs/*-parity.md` files.

## Works today

Infinite canvas, frames, layers, vector networks, booleans, auto layout (wrap and grid),
constraints, components, variants, styles, variables with modes, text with OpenType features,
gradients, effects, images, prototyping, a motion timeline, developer inspection with code export,
boards, comments, version history, branches, plugins, CLI and MCP automation, and live sessions as
a preview.

## Next

| Priority | Work | Why |
|---|---|---|
| P0 | Keep dependencies free of known vulnerabilities; fuzz the importers | Untrusted files |
| P1 | Check imports against a corpus of real design files | Only synthetic files were compared |
| P1 | Accounts and permissions for shared files | A link is the only access control |
| P2 | Spell check; team-wide library lists; passwords on share links | Missing everyday features |
| P2 | Signed installers and a hosted release pipeline | Builds are local and unsigned |
| P3 | GPU canvas | The canvas renders on the CPU |
| P4 | Screen reader testing with people; browser accessibility tree | Only tested by automation |
| P5 | Public plugin catalogue | Plugins install from files today |
