#!/bin/sh
# Install inside this checkout or extracted release. No sudo or profile edits.
set -eu
cd "$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)"
version=0.2.0
repo=''
offline=''
build=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --repo) [ "$#" -gt 1 ] || { echo "Missing OWNER/REPO" >&2; exit 2; }; repo=$2; shift;;
    --build) build=1;;
    --offline) offline=--offline;;
    -h|--help) echo "sh install.sh [--repo OWNER/REPO | --build] [--offline]"; exit 0;;
    *) echo "Unknown flag: $1" >&2; exit 2;;
  esac
  shift
done
case "$(uname -s):$(uname -m)" in
  Darwin:arm64|Darwin:aarch64) target=macos-arm64;;
  Darwin:x86_64) target=macos-x64;;
  Linux:x86_64|Linux:amd64) target=linux-x64;;
  Linux:arm64|Linux:aarch64) target=linux-arm64;;
  *) target=source;;
esac
if [ -L ./rhythm-market ]; then echo 'Unexpected executable symlink.' >&2; exit 1; fi
if [ "$build" = 1 ] && [ -n "$repo" ]; then echo 'Choose --repo or --build.' >&2; exit 2; fi
if [ ! -f ./rhythm-market ]; then
  tmp=$(mktemp -d ./.rm-setup.XXXXXXXX)
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 1' HUP INT TERM
  if [ "$build" = 0 ] && [ -n "$repo" ]; then
    [ -z "$offline" ] || { echo 'Offline mode forbids release downloads.' >&2; exit 1; }
    [ "$target" != source ] || { echo "Use --build for this platform." >&2; exit 1; }
    case "$repo" in *[!a-zA-Z0-9._/-]*|*..*|/*|*/|*/*/*|./*|*/.) echo 'Invalid repository.' >&2; exit 2;; esac
    case "$repo" in */*) :;; *) echo 'Expected OWNER/REPO' >&2; exit 2;; esac
    asset="RhythmMarket-v$version-$target.zip"
    url="https://github.com/$repo/releases/download/v$version"
    fetch() { curl -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --connect-timeout 20 --max-time 240 --retry 1 --output "$tmp/$1" "$url/$1"; }
    fetch SHA256SUMS.txt
    fetch "$asset"
    expected=$(awk -v name="$asset" '$2==name && NF==2 {print $1}' "$tmp/SHA256SUMS.txt")
    if command -v sha256sum >/dev/null; then
      actual=$(sha256sum "$tmp/$asset" | awk '{print $1}')
    else
      actual=$(shasum -a 256 "$tmp/$asset" | awk '{print $1}')
    fi
    [ "${#actual}" -eq 64 ] && [ "$actual" = "$expected" ] || { echo 'Release checksum mismatch.' >&2; exit 1; }
    unzip -p "$tmp/$asset" RhythmMarket/rhythm-market >"$tmp/executable"
  else
    if [ ! -f Cargo.toml ] || ! command -v cargo >/dev/null; then
      echo 'Get the matching prebuilt ZIP, pass --repo OWNER/REPO, or build from source with Rust 1.88+.' >&2; exit 1
    fi
    cargo build --release --locked $offline --target-dir target >&2
    cp target/release/rhythm-market "$tmp/executable"
  fi
  chmod 755 "$tmp/executable"
  [ "$("$tmp/executable" --version)" = "rhythm-market $version" ] || { echo 'Wrong binary version.' >&2; exit 1; }
  mv "$tmp/executable" ./rhythm-market
fi
chmod u+x ./rhythm-market
[ "$(./rhythm-market --version)" = "rhythm-market $version" ] || { echo "Use a fresh directory for v$version." >&2; exit 1; }
./rhythm-market setup --dir . $offline
