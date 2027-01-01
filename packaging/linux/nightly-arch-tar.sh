#!/usr/bin/env bash
# Stage the VEYRA Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
# package.sh stages bin/veyra-nightly alongside bin/veyra for tar/AppImage; remove it from
# the Arch handoff so arch-package.sh can rename bin/veyra -> bin/veyra-nightly cleanly.
rm -f "$stage/bin/veyra-nightly"
mkdir "$stage/bin/.veyra-nightly"
mv "$stage/bin/veyra" "$stage/bin/.veyra-nightly/veyra"
awk -v real='"$(dirname "$0")/.veyra-nightly/veyra"' '{ gsub(/@REAL_BIN@/, real); print }' \
  "$here/nightly-package-launch.sh" >"$stage/bin/veyra"
chmod 755 "$stage/bin/veyra"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
