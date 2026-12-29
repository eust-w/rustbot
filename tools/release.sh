#!/bin/sh
# Build the release archives, one for each edition:
#
#     tools/release.sh [--target TRIPLE] [EDITION...]
#
# An edition is a list of languages, such as `en`, `ja` or `en,ja,zh`, or `multi` for all of them. By default
# each language is built alone, and then `multi`.
# The archives and their checksums go to dist/. Nothing is uploaded.
set -eu
cd "$(dirname "$0")/.."

target=$(rustc -vV | sed -n 's/^host: //p')
built=target/release
if [ "${1:-}" = --target ]; then
    target=$2
    built=target/$target/release
    export CARGO_BUILD_TARGET="$target"
    shift 2
fi
[ $# -gt 0 ] || set -- en zh ja ko es fr de ru ar multi
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $target in *windows*) exe=rustbot.exe ;; *) exe=rustbot ;; esac

sha256=$(command -v sha256sum || echo "shasum -a 256")

mkdir -p dist
for languages in "$@"; do
    case $languages in
        multi) edition=multi languages=default ;;
        *,*) edition=multi-$(echo "$languages" | tr , -) ;;
        *) edition=$languages ;;
    esac
    name=rustbot-$version-$edition-$target
    cargo build --release --locked -p rustbot --no-default-features --features "$languages"
    rm -rf "dist/$name"
    mkdir "dist/$name"
    cp "$built/$exe" LICENSE README.md "dist/$name/"
    tar -czf "dist/$name.tar.gz" -C dist "$name"
    rm -r "dist/${name:?}"
    (cd dist && $sha256 "$name.tar.gz" > "$name.tar.gz.sha256")
    ls -lh "dist/$name.tar.gz"
done
