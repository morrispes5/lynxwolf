#!/usr/bin/env bash
# Verify the release gate on disposable copies with a test-only PKCS12.
set -euo pipefail
dir=$(mktemp -d)
trap 'rm -f "$dir"/{test.p12,a.apk,b.apk}; rmdir "$dir"' EXIT
export KEYSTORE_PASSWORD="test-password"
keytool -genkeypair -keystore "$dir/test.p12" -storetype PKCS12 -alias lynxwolf \
  -storepass:env KEYSTORE_PASSWORD -dname "CN=Test" -keyalg RSA -validity 7
KEYSTORE_B64=$(base64 -w0 "$dir/test.p12")
EXPECTED_SHA256=$(keytool -exportcert -alias lynxwolf -keystore "$dir/test.p12" \
  -storepass:env KEYSTORE_PASSWORD | sha256sum | cut -d' ' -f1)
export KEYSTORE_B64 EXPECTED_SHA256
for copy in "$dir/a.apk" "$dir/b.apk"; do
  cp "$1" "$copy"
  bash scripts/sign-android.sh "$copy"
done
cp "$1" "$dir/b.apk"
if EXPECTED_SHA256=$(printf '%064d' 0) bash scripts/sign-android.sh "$dir/b.apk"; then
  exit 1
fi
cmp "$1" "$dir/b.apk"
