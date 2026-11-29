#!/usr/bin/env bash
# Upgrade SnapPress on macOS from a GitHub release.
#
#   scripts/upgrade.sh              # latest release
#   scripts/upgrade.sh v0.1.5       # a specific release
#
# Requires network access to github.com; the gh CLI is used for downloads
# and the API when available, with a plain-curl fallback otherwise.
# Screen Recording and Accessibility may need to be granted once after a
# first install or after an update built under a different signing identity;
# releases signed with the same certificate keep them.
set -euo pipefail

REPO="CJ-1981/snappress"
APP="/Applications/SnapPress.app"
TMP="$(mktemp -d /tmp/snappress-upgrade.XXXXXX)"
detach() { hdiutil detach "$1" -quiet 2>/dev/null || true; }
cleanup() {
  [ -n "${MOUNT:-}" ] && detach "$MOUNT"
  rm -rf "$TMP"
}
trap cleanup EXIT

case "$(uname -m)" in
  arm64) ARCH="aarch64" ;;
  x86_64) ARCH="x64" ;;
  *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

WAS_RUNNING=0
if pgrep -f "$APP" >/dev/null; then
  WAS_RUNNING=1
  echo "==> stopping SnapPress"
  osascript -e 'tell application id "app.snappress.desktop" to quit' >/dev/null 2>&1 || true
  for _ in 1 2 3 4 5 6; do
    sleep 1
    pgrep -f "$APP" >/dev/null || break
  done
  if pgrep -f "$APP" >/dev/null; then
    pkill -f "$APP"
    sleep 2
  fi
fi

echo "==> resolving the release"
if [ $# -gt 0 ]; then
  TAG="${1#v}"
else
  [ -x "$(command -v gh)" ] && TAG="$(gh release list --repo "$REPO" --limit 1 --json tagName --jq '.[0].tagName' | sed 's/^v//')"
  [ -n "${TAG:-}" ] || TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | /usr/bin/python3 -c 'import json, sys; print(json.load(sys.stdin)["tag_name"].removeprefix("v"))')"
fi
[ -n "$TAG" ] || { echo "could not resolve a release" >&2; exit 1; }
ASSET="SnapPress_${TAG}_${ARCH}.dmg"
echo "==> downloading $ASSET from v$TAG"

if [ -x "$(command -v gh)" ]; then
  gh release download "v$TAG" --repo "$REPO" --pattern "$ASSET" --dir "$TMP" --clobber
else
  curl -fsSL -o "$TMP/$ASSET" "https://github.com/$REPO/releases/download/v$TAG/$ASSET"
fi
DMG="$TMP/$ASSET"
[ -f "$DMG" ] || { echo "download failed: $ASSET not found" >&2; exit 1; }

echo "==> verifying the checksum"
ACTUAL="$(shasum -a 256 "$DMG" | cut -d' ' -f1)"
EXPECTED="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/tags/v$TAG" | /usr/bin/python3 -c 'import json, sys; a = [x for x in json.load(sys.stdin)["assets"] if x["name"] == "'"$ASSET"'"]; print(a[0].get("digest", "").split(":")[-1])')"
if [ -z "$EXPECTED" ]; then
  echo "the release metadata has no digest; skipping verification" >&2
elif [ "$ACTUAL" != "$EXPECTED" ]; then
  echo "checksum mismatch: expected $EXPECTED, got $ACTUAL" >&2
  exit 1
else
  echo "checksum ok"
fi

echo "==> installing $ASSET (v$TAG)"
MOUNT="$(mktemp -d /tmp/snappress-mnt.XXXXXX)"
hdiutil attach "$DMG" -readonly -nobrowse -mountpoint "$MOUNT" -quiet
[ -d "$MOUNT/SnapPress.app" ] || { echo "the DMG does not contain SnapPress.app" >&2; detach "$MOUNT"; exit 1; }
rm -rf "$APP"
ditto "$MOUNT/SnapPress.app" "$APP"
detach "$MOUNT"

codesign --verify --deep --strict "$APP"
VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Contents/Info.plist")"
echo "installed SnapPress $VERSION"

echo "==> launching"
open "$APP"

echo "note: Screen Recording and Accessibility may need to be granted once"
echo "      after a first install or an update built under a different signing"
echo "      identity. The app banner will guide you."
