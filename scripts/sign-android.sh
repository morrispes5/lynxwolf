#!/usr/bin/env bash
# Replace the build-only signature. Check the resulting APK before allowing publication.
set -euo pipefail
set +x
umask 077
: "${KEYSTORE_B64:?missing keystore}" "${KEYSTORE_PASSWORD:?missing password}" "${EXPECTED_SHA256:?missing pin}"
[[ "$EXPECTED_SHA256" =~ ^[a-f0-9]{64}$ ]]
apk=$1
private=$(mktemp -d)
trap 'rm -f "$private/release.p12" "$private/signed.apk" "$private/signed.apk.idsig"; rmdir "$private"' EXIT
printf '%s' "$KEYSTORE_B64" | base64 -d > "$private/release.p12"
unset KEYSTORE_B64
apksigner sign --ks "$private/release.p12" --ks-pass env:KEYSTORE_PASSWORD \
  --ks-key-alias lynxwolf --out "$private/signed.apk" "$apk"
unset KEYSTORE_PASSWORD
report=$(apksigner verify --verbose --print-certs "$private/signed.apk")
actual=$(printf '%s\n' "$report" | sed -n 's/^Signer #[0-9]* certificate SHA-256 digest: //p')
if [[ "$actual" != "$EXPECTED_SHA256" ]]; then
  echo 'Unexpected release certificate. Publication blocked.' >&2
  exit 1
fi
mv "$private/signed.apk" "$apk"
echo "Verified release certificate $actual"
