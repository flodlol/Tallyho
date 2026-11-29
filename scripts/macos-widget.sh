#!/usr/bin/env bash
# Builds the WidgetKit extension, signs it with the Developer ID certificate,
# and prepares a Tauri config override that embeds it in Tallyho.app.
# Used by the release workflow on macOS runners. Needs APPLE_TEAM_ID,
# APPLE_CERTIFICATE (base64 .p12), APPLE_CERTIFICATE_PASSWORD and
# APPLE_SIGNING_IDENTITY in the environment. $1 = the tauri build args.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ARCH="x86_64"
[[ "${1:-}" == *aarch64* ]] && ARCH="arm64"
GROUP="${APPLE_TEAM_ID}.tallyho"

# Never echo commands (would print secrets) and always clean up signing material.
set +x
KEYCHAIN="$RUNNER_TEMP/widget-signing.keychain-db"
CERT="$RUNNER_TEMP/cert.p12"
cleanup() { rm -f "$CERT"; }
trap cleanup EXIT

# Import the signing certificate into a temporary keychain (deleted by the workflow's cleanup step).
KC_PASS="$(uuidgen)"
umask 077
printf '%s' "$APPLE_CERTIFICATE" | base64 --decode > "$CERT"
security create-keychain -p "$KC_PASS" "$KEYCHAIN"
security set-keychain-settings -lut 21600 "$KEYCHAIN"
security unlock-keychain -p "$KC_PASS" "$KEYCHAIN"
security import "$CERT" -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign -t cert -f pkcs12 -k "$KEYCHAIN" >/dev/null
rm -f "$CERT"
security list-keychains -d user -s "$KEYCHAIN" $(security list-keychains -d user | tr -d '"')
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$KC_PASS" "$KEYCHAIN" >/dev/null 2>&1

# Build the extension (unsigned), then sign it ourselves with the App Group entitlement.
brew list xcodegen >/dev/null 2>&1 || brew install xcodegen
cd "$ROOT/widgets/macos"
APP_GROUP="$GROUP" xcodegen generate
xcodebuild -project TallyhoWidget.xcodeproj -target TallyhoWidgetExtension -configuration Release \
  ARCHS="$ARCH" ONLY_ACTIVE_ARCH=NO APP_GROUP="$GROUP" MARKETING_VERSION="$(grep -m1 '"version"' "$ROOT/app/src-tauri/tauri.conf.json" | sed 's/[^0-9.]//g')" \
  CODE_SIGNING_ALLOWED=NO SYMROOT="$ROOT/widgets/macos/build" build | tail -5
APPEX="$ROOT/widgets/macos/build/Release/TallyhoWidget.appex"
test -d "$APPEX"

cat > "$RUNNER_TEMP/widget.entitlements" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>com.apple.security.app-sandbox</key><true/>
  <key>com.apple.security.application-groups</key><array><string>${GROUP}</string></array>
</dict></plist>
EOF
codesign --force --options runtime --timestamp --keychain "$KEYCHAIN" \
  --entitlements "$RUNNER_TEMP/widget.entitlements" --sign "$APPLE_SIGNING_IDENTITY" "$APPEX"

# Tallyho itself needs the same App Group to write the widget's snapshot.
cat > "$ROOT/app/src-tauri/entitlements.mac.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>com.apple.security.application-groups</key><array><string>${GROUP}</string></array>
</dict></plist>
EOF
cat > "$ROOT/app/src-tauri/tauri.macos-widget.conf.json" <<EOF
{ "bundle": { "macOS": {
  "files": { "PlugIns/TallyhoWidget.appex": "$APPEX" },
  "entitlements": "$ROOT/app/src-tauri/entitlements.mac.plist"
} } }
EOF

# The Rust build bakes the App Group into Tallyho; the tauri build merges the override.
echo "TALLYHO_APP_GROUP=$GROUP" >> "$GITHUB_ENV"
echo "EXTRA_TAURI_ARGS=--config $ROOT/app/src-tauri/tauri.macos-widget.conf.json" >> "$GITHUB_ENV"
echo "Widget built and signed for $ARCH with App Group $GROUP"
