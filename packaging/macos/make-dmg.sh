#!/usr/bin/env bash
set -euo pipefail
version=${1:?version}
arch=${2:?arch}
bin=${3:?binary directory}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/stage/Koe.app"
icons="$work/AppIcon.iconset"
mkdir -p "$icons" "$app/Contents/"{MacOS,Resources} release
for size in 16 32 128 256 512; do
  for scale in 1 2; do
    suffix=""
    if [[ $scale == 2 ]]; then suffix="@2x"; fi
    pixels=$((size * scale))
    sips -z "$pixels" "$pixels" docs/assets/logo.png --out "$icons/icon_${size}x${size}${suffix}.png" >/dev/null
  done
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/AppIcon.icns"
cp "$bin/koe" "$bin/koe-ctl" "$app/Contents/MacOS/"
cp LICENSE crates/koe-app/assets/fonts/*OFL.txt "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>dev.koe.app</string>
  <key>CFBundleName</key><string>Koe</string>
  <key>CFBundleExecutable</key><string>koe</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>AppIcon.icns</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSUIElement</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>NSMicrophoneUsageDescription</key><string>Koe записывает диктовку для локального распознавания речи.</string>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app/Contents/MacOS/koe-ctl"
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"
ln -s /Applications "$work/stage/Applications"
image="release/Koe-$version-macos-$arch.dmg"

create_and_verify_image() {
  local attempt verify_attempt delay

  for attempt in 1 2 3 4 5; do
    if [[ -e $image ]]; then rm -f "$image"; fi
    echo "hdiutil create: attempt $attempt/5 for $image"
    if hdiutil create -volname Koe -srcfolder "$work/stage" -format UDZO "$image"; then
      sync
      sleep 2
      for verify_attempt in 1 2; do
        echo "hdiutil verify: attempt $verify_attempt/2 (create attempt $attempt/5) for $image"
        if hdiutil verify "$image"; then
          return 0
        fi
        if [[ $verify_attempt == 1 ]]; then sleep 2; fi
      done
      echo "hdiutil verify failed after 2 attempts; recreating image on next attempt" >&2
    else
      echo "hdiutil create failed on attempt $attempt/5" >&2
    fi

    if [[ $attempt -lt 5 ]]; then
      delay=$((attempt * 5))
      echo "Retrying DMG creation in ${delay}s" >&2
      sleep "$delay"
    fi
  done

  echo "Failed to create and verify $image after 5 attempts" >&2
  return 1
}

create_and_verify_image
