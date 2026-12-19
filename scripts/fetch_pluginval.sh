#!/usr/bin/env bash
# macOS: fetches Tracktion's pluginval, which plugin_tests runs on the built VST3, from the
# project's releases page on GitHub, into <folder>/pluginval-<version>/pluginval.app, and writes its
# executable's path, what PLUGINVAL names for plugin_tests. Idempotent: the version already in place
# is not downloaded again. The archive is refused, before anything of it is extracted, unless its
# SHA-256 is the one written here.
# Usage: fetch_pluginval.sh <folder>
set -euo pipefail
VERSION=1.0.4
SHA256=3c4c533bda0c5059eea3ddaea752d757ee2025041f0f47e6bcb0e87f6082b29f
if [ $# -ne 1 ] || [ -z "$1" ]; then
  echo "Usage: fetch_pluginval.sh <folder>" >&2
  exit 2
fi
mkdir -p "$1"
folder="$(cd "$1" && pwd -P)"
installed="$folder/pluginval-$VERSION"
if [ ! -d "$installed" ]; then
  # Extracted beside its place, which it takes whole: a pass cut short leaves nothing there.
  new=$(mktemp -d "$folder/new.XXXXXX")
  trap 'rm -rf "$new"' EXIT
  url="https://github.com/Tracktion/pluginval/releases/download/v$VERSION/pluginval_macOS.zip"
  curl -fsSL -o "$new/pluginval.zip" "$url"
  actual=$(shasum -a 256 "$new/pluginval.zip" | cut -d' ' -f1)
  if [ "$actual" != "$SHA256" ]; then
    echo "fetch_pluginval: $url has the SHA-256 $actual, not $SHA256: refused" >&2
    exit 1
  fi
  mkdir "$new/extracted"
  ditto -x -k "$new/pluginval.zip" "$new/extracted"
  mv "$new/extracted" "$installed"
fi
executable="$installed/pluginval.app/Contents/MacOS/pluginval"
[ -x "$executable" ] || { echo "fetch_pluginval: no pluginval at $executable" >&2; exit 1; }
echo "$executable"
