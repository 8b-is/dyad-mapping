#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SAFARI_OUT_DIR="${SAFARI_OUT_DIR:-/Users/peterlodri/forge-workspace/target-safari-lens}"

mkdir -p "$SAFARI_OUT_DIR"

xcrun safari-web-extension-converter "$ROOT_DIR" \
  --project-location "$SAFARI_OUT_DIR" \
  --app-name "Sovereign Lens" \
  --bundle-identifier "is.8b.Sovereign-Lens" \
  --swift \
  --macos-only \
  --copy-resources \
  --no-open \
  --no-prompt \
  --force

PROJECT_PATH="$(find "$SAFARI_OUT_DIR" -maxdepth 3 -name "*.xcodeproj" | head -n 1)"
if [ -z "$PROJECT_PATH" ]; then
  echo "error: generated .xcodeproj not found inside $SAFARI_OUT_DIR" >&2
  exit 1
fi

DERIVED_DIR="${SAFARI_OUT_DIR}/DerivedData"
SCHEME_NAME="Sovereign Lens"
if ! xcodebuild -project "$PROJECT_PATH" -list 2>/dev/null | grep -Fq "        ${SCHEME_NAME}"; then
  SCHEME_NAME="$(xcodebuild -project "$PROJECT_PATH" -list 2>/dev/null | awk '/Schemes:/{f=1;next} f && NF{gsub(/^[ \t]+|[ \t]+$/,""); print; exit}')"
fi
xcodebuild \
  -project "$PROJECT_PATH" \
  -scheme "$SCHEME_NAME" \
  -configuration Release \
  -derivedDataPath "$DERIVED_DIR" \
  CODE_SIGNING_ALLOWED=NO \
  build

echo "Safari Web Extension built cleanly: $DERIVED_DIR/Build/Products/Release/Sovereign Lens.app"
