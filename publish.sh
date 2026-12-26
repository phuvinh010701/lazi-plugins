#!/bin/sh
# Signs the catalog and publishes it. Asks before it publishes; the Keychain may ask for its password.
set -e
cd "$(dirname "$0")"
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
serial=$(cargo run -q --release --locked --manifest-path tool/Cargo.toml -- sign "$out")
cat "$out/catalog.json"
printf '\nPublish this catalog (%s)? [y/N] ' "$serial"
read -r answer
[ "$answer" = y ] || exit 1
gh release create "catalog-$serial" "$out/catalog.json" "$out/catalog.json.sig" \
  --repo phuvinh010701/lazi-plugins --latest --title "Catalog $serial" --notes ""
