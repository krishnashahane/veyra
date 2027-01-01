# Security policy

## Reporting

Please report a vulnerability privately through
[GitHub's private vulnerability reporting](https://github.com/krishnashahane/veyra/security/advisories/new),
not in a public issue. Include the version, the steps and, when a file triggers it, the file.

## What is in scope

- **Files from others.** Opening or importing `.veyra`, `.fig`, `.jam`, `.sketch`, `.xd`, `.penpot`,
  SVG, JSON, images, video and fonts must never run code, read other files or exhaust memory.
- **Plugins** run in a metered WebAssembly interpreter with a memory cap and only the permissions
  their manifest asks for.
- **Automation.** `veyra-cli mcp` refuses to start without read and write folders and refuses files
  outside them. The control channel listens on loopback only.
- **Collaboration.** Share links and join codes are the access: there are no accounts. A server's
  operator can read the files stored on it.

## Defaults

VEYRA has no account and no telemetry, and ships no default sharing server.

## Dependencies

`cargo audit` runs on every push and weekly.
