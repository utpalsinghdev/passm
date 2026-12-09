#!/bin/sh
# Install release binaries or explicitly build from source.
set -eu

fail() { printf 'passm install: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
usage() {
    cat <<'EOF'
Usage: sh install.sh [--source] [--version TAG] [--install-dir DIR]
Installs passm, pass, GnuPG, Git and Vim. Default: checksum-verified release binary.
--source builds from GitHub (main by default), installing build tools and Rust.
Environment: PASSM_VERSION, PASSM_INSTALL_DIR (default: $HOME/.local/bin).
System dependency installation may ask for sudo through your terminal.
EOF
}

main() {
source_mode=false
tag=${PASSM_VERSION:-}
install_dir=${PASSM_INSTALL_DIR:-"$HOME/.local/bin"}
while [ "$#" -gt 0 ]; do
    case "$1" in
        --source) source_mode=true; shift ;;
        --version|--install-dir)
            [ "$#" -ge 2 ] && [ -n "$2" ] || fail "$1 needs a value"
            case "$1" in --version) tag=$2 ;; --install-dir) install_dir=$2 ;; esac
            shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) fail "unknown option: $1 (see --help)" ;;
    esac
done
case "$install_dir" in /*) ;; *) fail "install directory must be an absolute path" ;; esac
if [ -n "$tag" ]; then
    case "$tag" in v*) ;; *) tag="v$tag" ;; esac
    case "$tag" in *[!a-zA-Z0-9._-]*) fail "invalid release tag: $tag" ;; esac
fi

os=$(uname -s)
arch=$(uname -m)
case "$os" in
    Linux) os_part=unknown-linux-gnu ;;
    Darwin) os_part=apple-darwin ;;
    *) fail "unsupported OS: $os. Use Linux or macOS; on Windows use WSL with a Linux distribution." ;;
esac
case "$arch" in
    x86_64|amd64) arch_part=x86_64 ;;
    aarch64|arm64) arch_part=aarch64 ;;
    *) fail "unsupported architecture: $arch. Release installs support x86_64 and ARM64 Linux/macOS." ;;
esac
if [ "$os" = Linux ] && ! "$source_mode"; then
    # Release Linux binaries use glibc; musl users can explicitly build locally.
    if [ -e /etc/alpine-release ] || { have ldd && ldd --version 2>&1 | grep -qi musl; }; then
        fail "Linux releases require glibc. On musl/Alpine, rerun with --source."
    fi
fi

as_root() {
    if [ "$(id -u)" -eq 0 ]; then "$@";
    elif have sudo; then
        printf 'passm install: running sudo for system dependencies; any password prompt is from sudo.\n' >&2
        sudo "$@"
    else fail "system dependencies are missing and sudo is unavailable. Run as root or ask an administrator to install them."; fi
}

install_dependencies() {
    if [ "$os" = Darwin ]; then
        [ "$(id -u)" -ne 0 ] || fail "run this installer as your normal user; Homebrew does not support root."
        for brew_bin in /opt/homebrew/bin /usr/local/bin; do
            if [ -x "$brew_bin/brew" ]; then PATH="$brew_bin:$PATH"; export PATH; break; fi
        done
        if ! have brew; then
            printf 'passm install: installing Homebrew with its official installer; it may request administrator authorization.\n' >&2
            brew_setup=$(mktemp) || fail "could not create a Homebrew installer file"
            trap 'rm -f "$brew_setup"' 0
            curl --proto '=https' --tlsv1.2 -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh -o "$brew_setup" || fail "could not download the Homebrew installer"
            /bin/bash "$brew_setup" || fail "Homebrew installation did not complete; check its output and rerun"
            rm -f "$brew_setup"
            trap - 0
            for brew_bin in /opt/homebrew/bin /usr/local/bin; do
                if [ -x "$brew_bin/brew" ]; then PATH="$brew_bin:$PATH"; export PATH; break; fi
            done
            have brew || fail "Homebrew installed but brew is unavailable; check its installation output and rerun"
        fi
        brew install pass gnupg git vim curl coreutils gzip
        if "$source_mode" && ! xcode-select -p >/dev/null 2>&1; then
            xcode-select --install || true
            fail "finish installing Apple's Command Line Tools, then rerun with --source."
        fi
    elif have apt-get; then
        as_root apt-get update
        if "$source_mode"; then
            as_root apt-get install -y pass gnupg git vim curl ca-certificates tar gzip coreutils build-essential
        else as_root apt-get install -y pass gnupg git vim curl ca-certificates tar gzip coreutils; fi
    elif have dnf; then
        if "$source_mode"; then
            as_root dnf install -y pass gnupg2 git vim-enhanced curl ca-certificates tar gzip coreutils gcc gcc-c++ make
        else as_root dnf install -y pass gnupg2 git vim-enhanced curl ca-certificates tar gzip coreutils; fi
    elif have pacman; then
        if "$source_mode"; then
            as_root pacman -S --needed --noconfirm pass gnupg git vim curl ca-certificates tar gzip coreutils base-devel
        else as_root pacman -S --needed --noconfirm pass gnupg git vim curl ca-certificates tar gzip coreutils; fi
    elif have zypper; then
        if "$source_mode"; then
            as_root zypper --non-interactive install password-store gpg2 git vim curl ca-certificates tar gzip coreutils gcc gcc-c++ make
        else as_root zypper --non-interactive install password-store gpg2 git vim curl ca-certificates tar gzip coreutils; fi
    elif have apk; then
        if "$source_mode"; then
            as_root apk add pass gnupg git vim curl ca-certificates tar gzip coreutils build-base
        else as_root apk add pass gnupg git vim curl ca-certificates tar gzip coreutils; fi
    else
        fail "no supported package manager found. Install pass, GnuPG, Git, Vim, curl, CA certificates and tar manually (plus a C compiler/linker for --source), then rerun."
    fi
}

missing=false
for tool in pass gpg git vim curl tar gzip; do have "$tool" || missing=true; done
if ! have sha256sum && ! have shasum; then missing=true; fi
if "$source_mode"; then
    have cc || missing=true
    if [ "$os" = Darwin ] && ! xcode-select -p >/dev/null 2>&1; then missing=true; fi
fi
if "$missing"; then install_dependencies; fi
for tool in pass gpg git vim curl tar gzip; do have "$tool" || fail "$tool is still missing after dependency installation; check PATH and package-manager output"; done

repo=https://github.com/utpalsinghdev/passm
tmp=$(mktemp -d) || fail "could not create temporary directory"
trap 'rm -rf "$tmp"' 0
trap 'exit 1' HUP INT TERM

if "$source_mode"; then
    have cc || fail "a C compiler/linker is required for the source build"
    if ! have cargo && [ -x "$HOME/.cargo/bin/cargo" ]; then PATH="$HOME/.cargo/bin:$PATH"; export PATH; fi
    if ! have cargo; then
        printf 'passm install: installing Rust with rustup into your user account.\n' >&2
        curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$tmp/rustup.sh"
        sh "$tmp/rustup.sh" -y --profile minimal --default-toolchain stable --no-modify-path
        PATH="$HOME/.cargo/bin:$PATH"; export PATH
    fi
    have cargo || fail "Rust installation did not provide cargo on PATH"
    git clone --depth 1 --branch "${tag:-main}" "$repo.git" "$tmp/source"
    (cd "$tmp/source" && unset CARGO_BUILD_TARGET && cargo build --release --locked -p passm --target-dir "$tmp/build")
    binary="$tmp/build/release/passm"
else
    if have sha256sum; then hasher=sha256sum;
    elif have shasum; then hasher=shasum;
    else fail "install sha256sum (coreutils) or shasum before installing a release"; fi
    if [ -z "$tag" ]; then
        curl --proto '=https' --tlsv1.2 -fsSL "https://api.github.com/repos/utpalsinghdev/passm/releases/latest" -o "$tmp/release.json" ||
            fail "could not find a published release. Retry later, specify --version, or explicitly build with --source."
        tag=$(sed -n 's/.*"tag_name" *: *"\([^"]*\)".*/\1/p' "$tmp/release.json" | head -n 1)
        case "$tag" in ''|*[!a-zA-Z0-9._-]*) fail "invalid or missing latest release tag; use --version or --source" ;; esac
    fi
    name="passm-$tag-$arch_part-$os_part"
    archive="$name.tar.gz"
    url="$repo/releases/download/$tag/$archive"
    curl --proto '=https' --tlsv1.2 -fsSL "$url" -o "$tmp/archive" ||
        fail "could not download $url. Check the release, or explicitly build with --source."
    curl --proto '=https' --tlsv1.2 -fsSL "$url.sha256" -o "$tmp/checksum" ||
        fail "checksum download failed; refusing to install"
    expected=$(awk 'NR == 1 {print $1}' "$tmp/checksum")
    case "$expected" in ''|*[!0-9a-f]*) fail "malformed SHA-256 checksum; refusing to install" ;; esac
    [ "${#expected}" -eq 64 ] || fail "malformed SHA-256 checksum; refusing to install"
    if [ "$hasher" = sha256sum ]; then actual=$(sha256sum "$tmp/archive");
    else actual=$(shasum -a 256 "$tmp/archive"); fi
    actual=${actual%% *}
    [ "$actual" = "$expected" ] || fail "checksum mismatch; refusing to install"
    # Stream only the expected binary; never unpack archive paths onto disk.
    tar -xzOf "$tmp/archive" "$name/passm" > "$tmp/passm" || fail "archive does not contain $name/passm"
    binary="$tmp/passm"
fi

[ -s "$binary" ] || fail "build or archive produced no binary"
mkdir -p "$install_dir" || fail "could not create $install_dir; choose a writable --install-dir"
[ ! -d "$install_dir/passm" ] || fail "$install_dir/passm is a directory; choose another destination"
staged=$(mktemp "$install_dir/.passm.XXXXXX") || fail "cannot write to $install_dir"
trap 'rm -rf "$tmp"; rm -f "$staged"' 0
cp "$binary" "$staged"
chmod 755 "$staged"
mv -f "$staged" "$install_dir/passm"
printf 'passm installed to %s/passm\n' "$install_dir"
case ":$PATH:" in *":$install_dir:"*) ;; *) printf 'Add this directory to PATH in your shell configuration: %s\n' "$install_dir" ;; esac
printf 'Run passm to open your store or choose a GPG key for a new one. To create a key, use gpg --full-generate-key.\n'
}

main "$@"
