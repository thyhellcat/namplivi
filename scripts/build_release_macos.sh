#!/usr/bin/env bash
# macOS: builds Namplivi's release products in this clone and assembles them in build/release/:
# Namplivi.app with its engine and, in Contents/PlugIns, the plugin as Namplivi.vst3, which the
# application installs in the user's VST3 folder at launch, and as Namplivi.appex, the Audio Unit,
# an app extension macOS finds in the application itself, its code in Contents/Frameworks/
# NampliviAudioUnit.framework; beside it, LICENSE and THIRD-PARTY-LICENSES.txt (the clone's
# THIRD-PARTY-LICENSES-macOS.txt), also in the VST3's resources. Everything is signed ad hoc, the
# extension with its sandbox (installer/macos/NampliviAudioUnit.entitlements), without which macOS
# refuses it: scripts/sign_macos.sh signs,
# packs and notarises them. scripts\build_release.cmd is its Windows counterpart. Apple Silicon
# only.
# wxWidgets gets release folders of its own, since its debug and release builds differ:
# .cargo/config.toml names the debug ones and does not override variables already set. Both sit
# under build/wx/ in this clone, or under NAMPLIVI_WX_ROOT when an optional scripts/build_folders.sh
# sets it to a folder several clones share. A new pinned wxDragon changes WX_VERSION here.
# NAMPLIVI_ENGINE_TARGETS, when set, names the only engine targets built (scripts/build_engine.sh).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
bash scripts/build_engine.sh Release
WX_VERSION=0.9.25-06d1ea1
NAMPLIVI_WX_ROOT="$PWD/build/wx"
if [ -f scripts/build_folders.sh ]; then source scripts/build_folders.sh; fi
export WXWIDGETS_DIR="$NAMPLIVI_WX_ROOT/$WX_VERSION/release/wxWidgets"
export WXWIDGETS_BUILD_DIR="$NAMPLIVI_WX_ROOT/$WX_VERSION/release/wxwidgets_cmake_build"
export WXDRAGON_SYS_BUILD_DIR="$NAMPLIVI_WX_ROOT/$WX_VERSION/release/wxdragon_sys_cmake_build"
cargo build --release --locked -p namplivi
bash scripts/bundle_macos.sh release

out=build/release
built=build/cmake/Release/NampliviPlugin_artefacts/Release
rm -rf "$out"
mkdir -p "$out"
# ditto keeps the bundles' symbolic links and extended attributes as codesign wrote them.
ditto target/release/Namplivi.app "$out/Namplivi.app"
cp LICENSE "$out/LICENSE"
cp THIRD-PARTY-LICENSES-macOS.txt "$out/THIRD-PARTY-LICENSES.txt"
# Contents/PlugIns and Contents/Frameworks are where codesign seals nested bundles as code of the
# application.
carried="$out/Namplivi.app/Contents/PlugIns"
frameworks="$out/Namplivi.app/Contents/Frameworks"
mkdir -p "$carried" "$frameworks"
ditto "$built/VST3/Namplivi.vst3" "$carried/Namplivi.vst3"
ditto "$built/AUv3/Namplivi.appex" "$carried/Namplivi.appex"
ditto build/cmake/Release/NampliviAudioUnit.framework "$frameworks/NampliviAudioUnit.framework"
# The VST3 leaves the application for the user's plug-in folder: it takes the licences with it.
mkdir -p "$carried/Namplivi.vst3/Contents/Resources"
cp "$out/LICENSE" "$out/THIRD-PARTY-LICENSES.txt" "$carried/Namplivi.vst3/Contents/Resources/"
# The files added to its resources void the build's signature: signed again, ad hoc, inside out.
codesign --force --sign - "$carried/Namplivi.vst3"
codesign --force --sign - "$frameworks/NampliviAudioUnit.framework"
codesign --force --sign - --entitlements installer/macos/NampliviAudioUnit.entitlements "$carried/Namplivi.appex"
# The plugins added to it void the application's signature: signed again, ad hoc, after them.
codesign --force --sign - "$out/Namplivi.app"
echo "Release products in $PWD/$out"
