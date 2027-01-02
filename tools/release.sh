#!/bin/sh
# Build the release archives, one for each edition:
#
#     tools/release.sh [--target TRIPLE] [EDITION...]
#
# An edition is a list of languages, such as `en`, `ja` or `en,ja,zh`, or `multi` for all of them. By default
# each language is built alone, and then `multi`. CARGO_BUILD=zigbuild builds with cargo-zigbuild, which
# brings the linkers of other systems along.
# The archives and their checksums go to dist/. Nothing is uploaded. The names leave out the version, so
# that a link to the latest release stays the same.
set -eu
cd "$(dirname "$0")/.."

target=$(rustc -vV | sed -n 's/^host: //p')
built=target/release
cross=
if [ "${1:-}" = --target ]; then
    target=$2
    built=target/$target/release
    cross="--target $target"
    shift 2
fi
[ $# -gt 0 ] || set -- en zh ja ko es fr de ru ar multi

sha256=$(command -v sha256sum || echo "shasum -a 256")

mkdir -p dist
for languages in "$@"; do
    case $languages in
        multi) edition=multi languages=default ;;
        *,*) edition=multi-$(echo "$languages" | tr , -) ;;
        *) edition=$languages ;;
    esac
    name=rustbot-$edition-$target
    # shellcheck disable=SC2086
    cargo "${CARGO_BUILD:-build}" --release --locked -p rustbot --no-default-features --features "$languages,online" $cross
    rm -rf "dist/$name"
    mkdir "dist/$name"
    cp LICENSE THIRD-PARTY.txt README.md README.zh-CN.md "dist/$name/"
    case $target in
        *windows*)
            cp "$built/rustbot.exe" "dist/$name/"
            archive=$name.zip
            rm -f "dist/$archive"
            (cd dist && if command -v 7z > /dev/null; then 7z a -bso0 "$archive" "$name"; else zip -qr "$archive" "$name"; fi)
            ;;
        *)
            cp "$built/rustbot" "dist/$name/"
            archive=$name.tar.gz
            tar -czf "dist/$archive" -C dist "$name"
            ;;
    esac
    rm -r "dist/${name:?}"
    (cd dist && $sha256 "$archive" > "$archive.sha256")
    ls -lh "dist/$archive"
done
