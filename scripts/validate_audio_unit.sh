#!/usr/bin/env bash
# macOS: runs Apple's auval on the Audio Unit scripts/build_engine.sh built, each pass under a
# ceiling that kills it. The Audio Unit is an app extension, which macOS finds only in an
# application: one made in <folder>, which carries it and nothing else, is enough for auval.
# It leaves the extension registered from <folder> and that application's path recorded for the
# plugin (scripts/install_plugin_dev.sh): it is for a machine that is thrown away.
# Usage: validate_audio_unit.sh <folder>
# NAMPLIVI_AUVAL_CEILING, when set, replaces the ceiling of a pass, in seconds.
set -euo pipefail
if [ $# -ne 1 ] || [ -z "$1" ]; then
  echo "Usage: validate_audio_unit.sh <folder>" >&2
  exit 2
fi
mkdir -p "$1"
folder="$(cd "$1" && pwd -P)"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
app="$folder/Namplivi.app"
mkdir -p "$app/Contents/MacOS"
printf '#!/bin/sh\n' > "$app/Contents/MacOS/namplivi"
chmod +x "$app/Contents/MacOS/namplivi"
plutil -create xml1 "$app/Contents/Info.plist"
plutil -insert CFBundleIdentifier -string com.namplivi.app "$app/Contents/Info.plist"
plutil -insert CFBundleExecutable -string namplivi "$app/Contents/Info.plist"
plutil -insert CFBundlePackageType -string APPL "$app/Contents/Info.plist"
NAMPLIVI_VST3_DIR="$folder/VST3" bash scripts/install_plugin_dev.sh "$app"
# The alarm outlives the exec and kills auval; not every macOS has a `timeout`.
validate() {
  echo "==> auval $*"
  local code=0
  perl -e 'alarm shift; exec @ARGV or die "$ARGV[0]: $!\n"' "${NAMPLIVI_AUVAL_CEILING:-300}" auval "$@" || code=$?
  if [ "$code" = 142 ]; then echo "auval $* reached its ceiling and was killed." >&2; fi
  return "$code"
}
validate -v aufx Nplv Nmlv
# Out of process, as a sandboxed host loads it: in the extension's own sandbox.
validate -oop -v aufx Nplv Nmlv
echo "PASS auval"
