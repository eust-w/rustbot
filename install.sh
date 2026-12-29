#!/bin/sh
# Install RustBot on Linux or macOS:
#
#     curl -fsSL https://raw.githubusercontent.com/eust-w/rustbot/main/install.sh | sh
#     curl -fsSL https://raw.githubusercontent.com/eust-w/rustbot/main/install.sh | sh -s -- zh
#
# The argument is the edition: multi (the default), or one of en zh ja ko es fr de ru ar.
#
#     RUSTBOT_DIR      where the program goes; ~/.local/bin by default
#     RUSTBOT_VERSION  a tag such as v0.1.0; the latest release by default
set -eu

fail() {
    echo "install.sh: $*" >&2
    exit 1
}

# In a function, so that nothing runs if the download of this script is cut short.
main() {
    edition=${1:-multi}
    case $edition in
        multi | en | zh | ja | ko | es | fr | de | ru | ar) ;;
        *) fail "no edition '$edition'; choose multi, en, zh, ja, ko, es, fr, de, ru or ar" ;;
    esac
    dir=${RUSTBOT_DIR:-$HOME/.local/bin}
    machine=$(uname -m)
    case $(uname -s) in
        Linux)
            case $machine in
                x86_64 | amd64) target=x86_64-unknown-linux-musl ;;
                aarch64 | arm64) target=aarch64-unknown-linux-musl ;;
                armv7l | armv8l) target=armv7-unknown-linux-musleabihf ;;
                riscv64) target=riscv64gc-unknown-linux-musl ;;
                *) fail "no package for Linux on $machine; build it from source" ;;
            esac
            ;;
        Darwin)
            case $machine in
                arm64) target=aarch64-apple-darwin ;;
                x86_64) target=x86_64-apple-darwin ;;
                *) fail "no package for macOS on $machine" ;;
            esac
            ;;
        *) fail "this script is for Linux and macOS; Windows packages are at https://github.com/eust-w/rustbot/releases" ;;
    esac

    releases=https://github.com/eust-w/rustbot/releases
    if [ -n "${RUSTBOT_VERSION:-}" ]; then
        from=$releases/download/$RUSTBOT_VERSION
    else
        from=$releases/latest/download
    fi
    from=${RUSTBOT_FROM:-$from}
    name=rustbot-$edition-$target
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT

    echo "Downloading $name"
    curl -fsSL "$from/$name.tar.gz" -o "$tmp/$name.tar.gz" || fail "could not download $from/$name.tar.gz"
    curl -fsSL "$from/SHA256SUMS" -o "$tmp/SHA256SUMS" || fail "could not download the checksums"
    grep " $name.tar.gz\$" "$tmp/SHA256SUMS" > "$tmp/sum" || fail "no checksum for $name.tar.gz"
    if command -v sha256sum > /dev/null; then sha256="sha256sum"; else sha256="shasum -a 256"; fi
    (cd "$tmp" && $sha256 -c sum > /dev/null 2>&1) || fail "the checksum of $name.tar.gz is wrong; nothing was installed"

    tar -xzf "$tmp/$name.tar.gz" -C "$tmp"
    mkdir -p "$dir"
    # Moved into place, so that a copy that is running is not written over.
    cp "$tmp/$name/rustbot" "$dir/.rustbot.new"
    chmod 755 "$dir/.rustbot.new"
    mv "$dir/.rustbot.new" "$dir/rustbot"
    "$dir/rustbot" --version
    echo "Installed $dir/rustbot"
    case ":$PATH:" in
        *":$dir:"*) ;;
        *) echo "$dir is not in PATH; add it, or run $dir/rustbot" ;;
    esac
}

main "$@"
