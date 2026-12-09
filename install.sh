#!/bin/sh
# Install release binaries or explicitly build from source.
set -eu

fail() { printf 'passm install: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }
usage() {
    cat <<'EOF'
Usage: sh install.sh [--ref BRANCH] [--source] [--version TAG] [--install-dir DIR]
Installs dependencies, configures PATH, and opens passm in your terminal.
--ref builds a branch or tag, installing build tools and Rust automatically.
--source builds main, or the tag selected by --version.
--no-start skips key setup and launching; --no-path leaves shell files unchanged.
--update-only requires --version and skips dependencies, PATH changes and startup.
--verbose shows package-manager and source-build output, hidden on success by default.
Environment: PASSM_VERSION, PASSM_INSTALL_DIR (default: $HOME/.local/bin).
Without source options, installs a checksum-verified published release.
System dependencies and first-time key setup may need interactive authorization.
EOF
}

append_path() {
    profile=$1
    if [ ! -f "$profile" ] || ! grep -F -q -- "$path_line" "$profile"; then
        mkdir -p "${profile%/*}"
        printf '\n# passm\n%s\n' "$path_line" >> "$profile"
        printf 'passm install: configured PATH in %s\n' "$profile"
    fi
}

configure_path() {
    if [ "$os" != Darwin ]; then
        case ":$PATH:" in *":$install_dir:"*) return ;; esac
    fi
    shell_dir=$(printf '%s' "$install_dir" | sed "s/'/'\\\\''/g")
    path_prefix=$shell_dir
    brew_prefix=
    if [ "$os" = Darwin ] && have brew; then
        brew_prefix=$(brew --prefix | sed "s/'/'\\\\''/g")
        case "$brew_prefix" in
            /*) path_prefix="$path_prefix:$brew_prefix/bin:$brew_prefix/sbin" ;;
            *) brew_prefix= ;;
        esac
    fi
    path_line="export PATH='$path_prefix':\"\$PATH\""
    login_shell=${SHELL:-sh}
    case "${login_shell##*/}" in
        zsh) append_path "${ZDOTDIR:-$HOME}/.zshrc" ;;
        bash)
            append_path "$HOME/.bashrc"
            if [ -f "$HOME/.bash_profile" ]; then append_path "$HOME/.bash_profile";
            elif [ -f "$HOME/.bash_login" ]; then append_path "$HOME/.bash_login";
            else append_path "$HOME/.profile"; fi ;;
        fish)
            path_line="fish_add_path -- '$shell_dir'"
            if [ -n "$brew_prefix" ]; then
                path_line="$path_line '$brew_prefix/bin' '$brew_prefix/sbin'"
            fi
            append_path "${XDG_CONFIG_HOME:-$HOME/.config}/fish/config.fish" ;;
        *) append_path "$HOME/.profile" ;;
    esac
}

main() {
source_mode=false
verbose=false
update_only=false
start=true
update_path=true
source_ref=
tag=${PASSM_VERSION:-}
install_dir=${PASSM_INSTALL_DIR:-"$HOME/.local/bin"}
while [ "$#" -gt 0 ]; do
    case "$1" in
        --source) source_mode=true; shift ;;
        --verbose) verbose=true; shift ;;
        --update-only) update_only=true; start=false; update_path=false; shift ;;
        --no-start) start=false; shift ;;
        --no-path) update_path=false; shift ;;
        --ref|--version|--install-dir)
            [ "$#" -ge 2 ] && [ -n "$2" ] || fail "$1 needs a value"
            case "$1" in
                --ref) source_ref=$2; source_mode=true ;;
                --version) tag=$2 ;;
                --install-dir) install_dir=$2 ;;
            esac
            shift 2 ;;
        -h|--help) usage; exit 0 ;;
        *) fail "unknown option: $1 (see --help)" ;;
    esac
done
case "$install_dir" in /*) ;; *) fail "install directory must be an absolute path" ;; esac
case "$install_dir" in *:*|*'
'*) fail "install directory cannot contain a colon or newline" ;; esac
if [ -n "$source_ref" ]; then
    [ -z "$tag" ] || fail "choose --ref or --version, not both"
    case "$source_ref" in -*|*[!a-zA-Z0-9._/-]*) fail "invalid source ref" ;; esac
fi
if [ -n "$tag" ]; then
    case "$tag" in v*) ;; *) if ! "$update_only"; then tag="v$tag"; fi ;; esac
    case "$tag" in *[!a-zA-Z0-9._-]*) fail "invalid release tag: $tag" ;; esac
fi

if "$update_only"; then
    [ -n "$tag" ] && ! "$source_mode" || fail "--update-only requires --version and cannot build from source"
    start=false
    update_path=false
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

tmp=$(mktemp -d) || fail "could not create temporary directory"
trap 'rm -rf "$tmp"' 0
trap 'exit 1' HUP INT TERM

run_logged() {
    if "$verbose"; then
        "$@"
    elif "$@" > "$tmp/output.log" 2>&1; then
        rm -f "$tmp/output.log"
    else
        printf 'passm install: command failed; output follows:\n' >&2
        cat "$tmp/output.log" >&2
        rm -f "$tmp/output.log"
        return 1
    fi
}

as_root() {
    if [ "$(id -u)" -eq 0 ]; then run_logged "$@";
    elif have sudo; then
        sudo -v || fail "administrator authorization failed; no packages were installed"
        run_logged sudo -n "$@"
    else fail "system dependencies are missing and sudo is unavailable. Run as root or ask an administrator to install them."; fi
}

install_dependencies() {
    if [ "$os" = Darwin ]; then
        [ "$(id -u)" -ne 0 ] || fail "run this installer as your normal user; Homebrew does not support root."
        for brew_bin in /opt/homebrew/bin /usr/local/bin; do
            if [ -x "$brew_bin/brew" ]; then PATH="$brew_bin:$PATH"; export PATH; break; fi
        done
        manager=brew;
    elif have apt-get; then manager=apt;
    elif have dnf; then manager=dnf;
    elif have pacman; then manager=pacman;
    elif have zypper; then manager=zypper;
    elif have apk; then manager=apk;
    else fail "no supported package manager found. Install the missing tools manually, then rerun."; fi

    set --
    for tool in pass gpg git vim curl tar gzip; do
        if ! have "$tool"; then
            case "$manager:$tool" in
                zypper:pass) package=password-store ;;
                dnf:gpg) package=gnupg2 ;;
                zypper:gpg) package=gpg2 ;;
                *:gpg) package=gnupg ;;
                dnf:vim) package=vim-enhanced ;;
                *) package=$tool ;;
            esac
            set -- "$@" "$package"
        fi
    done
    if ! have sha256sum && ! have shasum; then set -- "$@" coreutils; fi
    if [ "$os" = Linux ] && ! have_ca_bundle; then set -- "$@" ca-certificates; fi
    if "$source_mode" && [ "$os" = Linux ] && ! have cc; then
        case "$manager" in
            apt) set -- "$@" build-essential ;;
            pacman) set -- "$@" base-devel ;;
            apk) set -- "$@" build-base ;;
            *) set -- "$@" gcc gcc-c++ make ;;
        esac
    fi
    if [ "$#" -gt 0 ]; then
        printf 'passm install: installing missing packages: %s\n' "$*"
    fi
    if [ "$os" = Darwin ]; then
        if [ "$#" -gt 0 ] && ! have brew; then
            printf 'passm install: installing Homebrew with its official installer; it may request administrator authorization.\n' >&2
            brew_setup="$tmp/homebrew.sh"
            curl --disable --proto '=https' --proto-redir '=https' --tlsv1.2 --connect-timeout 10 --max-time 120 -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh -o "$brew_setup" || fail "could not download the Homebrew installer"
            if ( : </dev/tty ) 2>/dev/null; then
                /bin/bash "$brew_setup" </dev/tty || fail "Homebrew installation did not complete; check its output and rerun"
            else
                NONINTERACTIVE=1 /bin/bash "$brew_setup" || fail "Homebrew installation needs an interactive terminal or preauthorized administrator access"
            fi
            rm -f "$brew_setup"
            for brew_bin in /opt/homebrew/bin /usr/local/bin; do
                if [ -x "$brew_bin/brew" ]; then PATH="$brew_bin:$PATH"; export PATH; break; fi
            done
            have brew || fail "Homebrew installed but brew is unavailable; check its installation output and rerun"
        fi
        if [ "$#" -gt 0 ]; then run_logged brew install "$@"; fi
        if "$source_mode" && ! xcode-select -p >/dev/null 2>&1; then
            xcode-select --install || true
            printf 'passm install: finish the Command Line Tools dialog; installation will continue automatically.\n'
            attempts=0
            until xcode-select -p >/dev/null 2>&1; do
                attempts=$((attempts + 1))
                [ "$attempts" -lt 120 ] || fail "Command Line Tools were not installed within ten minutes; rerun when they are ready"
                sleep 5
            done
        fi
    elif [ "$#" -gt 0 ]; then
        case "$manager" in
            apt)
                as_root apt-get update
                as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends -o Dpkg::Options::=--force-confold "$@" ;;
            dnf) as_root dnf install -y "$@" ;;
            pacman) as_root pacman -S --needed --noconfirm "$@" ;;
            zypper) as_root zypper --non-interactive install "$@" ;;
            apk) as_root apk add "$@" ;;
        esac
    fi
}

have_ca_bundle() {
    [ -s /etc/ssl/certs/ca-certificates.crt ] ||
        [ -s /etc/pki/tls/certs/ca-bundle.crt ] || [ -s /etc/ssl/cert.pem ]
}

if ! "$update_only"; then
missing=false
for tool in pass gpg git vim curl tar gzip; do have "$tool" || missing=true; done
if ! have sha256sum && ! have shasum; then missing=true; fi
if [ "$os" = Linux ] && ! have_ca_bundle; then missing=true; fi
if "$source_mode"; then
    have cc || missing=true
    if [ "$os" = Darwin ] && ! xcode-select -p >/dev/null 2>&1; then missing=true; fi
fi
if "$missing"; then install_dependencies; fi
for tool in pass gpg git vim curl tar gzip; do have "$tool" || fail "$tool is still missing after dependency installation; check PATH and package-manager output"; done

fi
for tool in curl tar gzip; do have "$tool" || fail "$tool is required; install it manually and retry"; done

repo=https://github.com/utpalsinghdev/passm

if "$source_mode"; then
    have cc || fail "a C compiler/linker is required for the source build"
    if ! have cargo && [ -x "$HOME/.cargo/bin/cargo" ]; then PATH="$HOME/.cargo/bin:$PATH"; export PATH; fi
    if ! have cargo; then
        printf 'passm install: installing Rust with rustup into your user account.\n' >&2
        curl --disable --proto '=https' --proto-redir '=https' --tlsv1.2 --connect-timeout 10 --max-time 120 -fsSL https://sh.rustup.rs -o "$tmp/rustup.sh"
        run_logged sh "$tmp/rustup.sh" -y --profile minimal --default-toolchain stable --no-modify-path
        PATH="$HOME/.cargo/bin:$PATH"; export PATH
    fi
    have cargo || fail "Rust installation did not provide cargo on PATH"
    printf 'passm install: building from source; this can take a few minutes.\n'
    run_logged git clone --depth 1 --branch "${source_ref:-${tag:-main}}" "$repo.git" "$tmp/source"
    (cd "$tmp/source" && unset CARGO_BUILD_TARGET && run_logged cargo build --release --locked -p passm --target-dir "$tmp/build")
    binary="$tmp/build/release/passm"
else
    if have sha256sum; then hasher=sha256sum;
    elif have shasum; then hasher=shasum;
    else fail "install sha256sum (coreutils) or shasum before installing a release"; fi
    if [ -z "$tag" ]; then
        printf 'passm install: finding the latest release.\n'
        curl --disable --proto '=https' --proto-redir '=https' --tlsv1.2 --connect-timeout 10 --max-time 120 -fsSL "https://api.github.com/repos/utpalsinghdev/passm/releases/latest" -o "$tmp/release.json" ||
            fail "could not find a published release. Retry later, specify --version, or explicitly build with --source."
        tag=$(sed -n 's/.*"tag_name" *: *"\([^"]*\)".*/\1/p' "$tmp/release.json" | head -n 1)
        case "$tag" in ''|*[!a-zA-Z0-9._-]*) fail "invalid or missing latest release tag; use --version or --source" ;; esac
    fi
    printf 'passm install: downloading release %s.\n' "$tag"
    name="passm-$tag-$arch_part-$os_part"
    archive="$name.tar.gz"
    url="$repo/releases/download/$tag/$archive"
    curl --disable --proto '=https' --proto-redir '=https' --tlsv1.2 --connect-timeout 10 --max-time 120 -fsSL "$url" -o "$tmp/archive" ||
        fail "could not download $url. Check the release, or explicitly build with --source."
    curl --disable --proto '=https' --proto-redir '=https' --tlsv1.2 --connect-timeout 10 --max-time 120 -fsSL "$url.sha256" -o "$tmp/checksum" ||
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
if "$update_path"; then configure_path; fi
PATH="$install_dir:$PATH"; export PATH
if "$start" && ( : </dev/tty ) 2>/dev/null; then
    GPG_TTY=$(tty </dev/tty); export GPG_TTY
    if [ ! -f "${PASSWORD_STORE_DIR:-$HOME/.password-store}/.gpg-id" ]; then
        gpg --batch --with-colons --list-secret-keys > "$tmp/keys" ||
            fail "could not inspect GPG keys; installation is complete, but setup could not start"
        if ! grep -q '^sec:' "$tmp/keys"; then
            printf 'passm install: no secret key found. GnuPG will ask for your identity and passphrase now.\n'
            gpg --full-generate-key </dev/tty >/dev/tty 2>&1 ||
                fail "key setup was cancelled or failed; passm is installed and can be opened later"
        fi
    fi
    "$install_dir/passm" </dev/tty >/dev/tty 2>&1
else
    printf 'Installation complete. Run %s/passm in a terminal.\n' "$install_dir"
fi
}

main "$@"
