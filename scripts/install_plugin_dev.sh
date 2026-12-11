#!/usr/bin/env bash
# macOS: development install of the plugin, outside a release: copies the VST3 bundle that
# scripts/build_engine.sh built into the user's VST3 folder, puts the Audio Unit, an app extension,
# with its framework into the given application, signed ad hoc with its sandbox entitlements, and
# has macOS register it there; and records the given application where the VST3 looks for it first (the
# ApplicationPath preference of the com.namplivi.app domain). It builds nothing and copies no engine:
# Namplivi.app carries its own, which scripts/bundle_macos.sh put there.
# scripts\install_plugin_dev.cmd is its Windows counterpart.
# Usage: install_plugin_dev.sh path/to/Namplivi.app
# NAMPLIVI_VST3_DIR, when set, replaces the user's VST3 folder. NAMPLIVI_REGISTER=0 leaves the
# Audio Unit unregistered: macOS then knows nothing of it.
set -euo pipefail
if [ $# -ne 1 ] || [ -z "$1" ]; then
  echo "Usage: install_plugin_dev.sh path/to/Namplivi.app"
  echo "Installs the plugin as VST3 and as the application's Audio Unit, and records that application's path for the plugin."
  exit 2
fi
if [ ! -d "$1" ] || [ ! -d "$1/Contents/MacOS" ]; then
  echo "No application bundle at $1: give the path of Namplivi.app."
  exit 2
fi
app="$(cd "$1" && pwd -P)"
cd "$(dirname "${BASH_SOURCE[0]}")/.."
release="build/cmake/Release"
built="$release/NampliviPlugin_artefacts/Release"
vst3_bundle="$built/VST3/Namplivi.vst3"
appex="$built/AUv3/Namplivi.appex"
framework="$release/NampliviAudioUnit.framework"
for bundle in "$vst3_bundle" "$appex" "$framework"; do
  [ -d "$bundle" ] || { echo "$bundle not found: run scripts/build_engine.sh first."; exit 1; }
done
vst3="${NAMPLIVI_VST3_DIR:-$HOME/Library/Audio/Plug-Ins/VST3}"
mkdir -p "$vst3"
rm -rf "$vst3/Namplivi.vst3"
cp -R "$vst3_bundle" "$vst3/Namplivi.vst3"
mkdir -p "$app/Contents/PlugIns" "$app/Contents/Frameworks"
rm -rf "$app/Contents/PlugIns/Namplivi.appex" "$app/Contents/Frameworks/NampliviAudioUnit.framework"
ditto "$appex" "$app/Contents/PlugIns/Namplivi.appex"
ditto "$framework" "$app/Contents/Frameworks/NampliviAudioUnit.framework"
# macOS runs an extension only in its sandbox; the application's signature seals what it carries.
codesign --force --sign - "$app/Contents/Frameworks/NampliviAudioUnit.framework"
codesign --force --sign - --entitlements installer/macos/NampliviAudioUnit.entitlements "$app/Contents/PlugIns/Namplivi.appex"
codesign --force --sign - "$app"
if [ "${NAMPLIVI_REGISTER:-1}" != 0 ]; then
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f -R "$app"
  pluginkit -a "$app/Contents/PlugIns/Namplivi.appex"
  # Hosts see the extension once the user's registrar starts again.
  killall -9 AudioComponentRegistrar 2>/dev/null || true
fi
defaults write com.namplivi.app ApplicationPath -string "$app"
echo "Plugin installed in $vst3/Namplivi.vst3 and in $app/Contents/PlugIns/Namplivi.appex, application path $app recorded."
