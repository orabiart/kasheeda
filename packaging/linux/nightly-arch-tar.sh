#!/usr/bin/env bash
# Stage the VectorCraft Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.kasheeda-nightly"
# The GUI goes into the hidden folder; `bin/kasheeda` below is the launcher that starts it.
mv "$stage/bin/kasheeda-bin" "$stage/bin/.kasheeda-nightly/kasheeda-bin"
cp "$here/nightly-launch.sh" "$stage/bin/kasheeda"
chmod 755 "$stage/bin/kasheeda"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
