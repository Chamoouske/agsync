#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 <version> <release-download-url> <dist-dir>" >&2
  exit 2
fi

version=$1
base=$2
dist=$3

if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "version must be X.Y.Z without the v: $version" >&2
  exit 1
fi

nsis=agsync-desktop-x86_64-setup.exe
msi=agsync-desktop-x86_64.msi
appimage=agsync-desktop-x86_64.AppImage

for asset in "$nsis" "$msi" "$appimage"; do
  if [ ! -s "$dist/$asset.sig" ]; then
    echo "missing or empty updater signature: $dist/$asset.sig" >&2
    exit 1
  fi
done

jq -n \
  --arg version "$version" \
  --arg date "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --arg base "$base" \
  --arg nsis "$nsis" --rawfile nsis_sig "$dist/$nsis.sig" \
  --arg msi "$msi" --rawfile msi_sig "$dist/$msi.sig" \
  --arg appimage "$appimage" --rawfile appimage_sig "$dist/$appimage.sig" \
  '
  def entry($file; $sig): {signature: ($sig | rtrimstr("\n")), url: "\($base)/\($file)"};
  {
    version: $version,
    pub_date: $date,
    platforms: {
      "windows-x86_64-nsis": entry($nsis; $nsis_sig),
      "windows-x86_64-msi": entry($msi; $msi_sig),
      "windows-x86_64": entry($nsis; $nsis_sig),
      "linux-x86_64-appimage": entry($appimage; $appimage_sig),
      "linux-x86_64": entry($appimage; $appimage_sig)
    }
  }'
