#!/usr/bin/env bash
# Run on the owner's computer. Only encrypted Actions secrets leave the machine.
set -euo pipefail
set +x
umask 077
repo=morrispes5/lynxwolf
key="${HOME}/.lynxwolf/lynxwolf-play.p12"
for tool in keytool gh openssl base64; do command -v "$tool" >/dev/null; done
# Check access before generating anything. A partial setup is safe to resume.
names=$(gh secret list --repo "$repo" --json name --jq '.[].name')
pins=$(gh variable list --repo "$repo" --json name,value --jq '.[] | select(.name=="ANDROID_SIGNER_SHA256") | .value')
if [[ ! -f "$key" ]]; then
  if [[ -n "$pins" || "$names" == *ANDROID_KEYSTORE* ]]; then
    echo "Existing signing configuration. Restore the original keystore to $key first." >&2
    exit 1
  fi
  mkdir -p "$(dirname "$key")"
  echo "Choose a strong password and keep it in your password manager."
  keytool -genkeypair -keystore "$key" -storetype PKCS12 -alias lynxwolf \
    -keyalg RSA -keysize 3072 -validity 20000 -dname "CN=Lynxwolf Play"
fi
read -r -s -p 'Enter the keystore password again to verify and upload: ' PASSWORD
echo
export PASSWORD
trap 'unset PASSWORD' EXIT
fingerprint=$(keytool -exportcert -alias lynxwolf -keystore "$key" -storepass:env PASSWORD |
  openssl dgst -sha256 -binary | od -An -tx1 | tr -d ' \n')
[[ "$fingerprint" =~ ^[a-f0-9]{64}$ ]]
if [[ -n "$pins" && "$pins" != "$fingerprint" ]]; then
  echo "Certificate mismatch. Restore the original keystore. Nothing uploaded." >&2
  exit 1
fi
echo "Keep an offline copy of $key and its password separately."
echo "Public signer SHA-256 $fingerprint"
# Never pass the private key or password in a process argument.
export -n PASSWORD
gh variable set ANDROID_SIGNER_SHA256 --repo "$repo" --body "$fingerprint"
base64 < "$key" | tr -d '\n' | gh secret set ANDROID_KEYSTORE_B64 --repo "$repo"
printf '%s' "$PASSWORD" | gh secret set ANDROID_KEYSTORE_PASSWORD --repo "$repo"
unset PASSWORD
gh workflow run android.yml --ref main --repo "$repo"
