#!/bin/sh
# Install passm from GitHub Releases on Linux and macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh
#
# PASSM_VERSION selects a release tag (default: the latest release).
# PASSM_INSTALL_DIR selects the install directory (default: $HOME/.local/bin).

main() {
	set -eu

	fail() {
		echo "passm install: $1" >&2
		exit 1
	}

	warn() {
		echo "passm install: warning: $1" >&2
	}

	need() {
		command -v "$1" >/dev/null 2>&1 || fail "$1 is required but was not found on PATH"
	}

	repo="utpalsinghdev/passm"
	releases="https://github.com/$repo/releases"

	for tool in curl tar uname mktemp; do
		need "$tool"
	done
	if command -v sha256sum >/dev/null 2>&1; then
		hasher="sha256sum"
	elif command -v shasum >/dev/null 2>&1; then
		hasher="shasum"
	else
		fail "sha256sum or shasum is required"
	fi

	os=$(uname -s)
	case "$os" in
	Linux) os_part="unknown-linux-gnu" ;;
	Darwin) os_part="apple-darwin" ;;
	*) fail "unsupported operating system: $os. See $releases" ;;
	esac

	arch=$(uname -m)
	case "$arch" in
	x86_64 | amd64) arch_part="x86_64" ;;
	aarch64 | arm64) arch_part="aarch64" ;;
	*) fail "unsupported architecture: $arch. See $releases" ;;
	esac

	target="$arch_part-$os_part"

	tag="${PASSM_VERSION:-}"
	if [ -z "$tag" ]; then
		tag=$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" |
			sed -n 's/.*"tag_name" *: *"\([^"]*\)".*/\1/p' |
			head -n 1)
		[ -n "$tag" ] || fail "could not find the latest release tag. See $releases"
	else
		case "$tag" in
		v*) ;;
		*) tag="v$tag" ;;
		esac
	fi

	install_dir="${PASSM_INSTALL_DIR:-}"
	if [ -z "$install_dir" ]; then
		install_dir="$HOME/.local/bin"
	fi

	name="passm-$tag-$target"
	archive="$name.tar.gz"
	url="$releases/download/$tag/$archive"

	tmp=$(mktemp -d) || fail "could not create a temporary directory"
	trap 'rm -rf "$tmp"' EXIT
	trap 'exit 1' HUP INT TERM

	curl -fsSL -o "$tmp/$archive" "$url" || fail "could not download $url"
	curl -fsSL -o "$tmp/$archive.sha256" "$url.sha256" ||
		fail "could not download $url.sha256; refusing to install without a checksum"

	expected=$(sed -n 1p "$tmp/$archive.sha256" | cut -d ' ' -f 1)
	if [ "$hasher" = "sha256sum" ]; then
		actual=$(sha256sum "$tmp/$archive" | cut -d ' ' -f 1)
	else
		actual=$(shasum -a 256 "$tmp/$archive" | cut -d ' ' -f 1)
	fi
	malformed="checksum file $archive.sha256 is missing or malformed; refusing to install"
	case "$expected" in
	*[!0-9a-f]*) fail "$malformed" ;;
	esac
	[ "${#expected}" -eq 64 ] || fail "$malformed"
	if [ "$expected" != "$actual" ]; then
		fail "checksum mismatch for $archive: expected $expected, got $actual; refusing to install"
	fi

	tar -xzf "$tmp/$archive" -C "$tmp" || fail "could not extract $archive"
	[ -f "$tmp/$name/passm" ] || fail "$archive does not contain $name/passm"

	mkdir -p "$install_dir" || fail "could not create $install_dir"
	cp "$tmp/$name/passm" "$install_dir/passm" || fail "could not copy passm to $install_dir"
	chmod 755 "$install_dir/passm" || fail "could not make $install_dir/passm executable"

	echo "passm $tag installed to $install_dir/passm"

	case ":$PATH:" in
	*":$install_dir:"*) ;;
	*)
		warn "$install_dir is not on PATH. Add it with:"
		warn "  export PATH=\"$install_dir:\$PATH\""
		;;
	esac
	if ! command -v pass >/dev/null 2>&1; then
		warn "pass is not on PATH. passm needs pass to read the store."
	fi
	if ! command -v gpg >/dev/null 2>&1 && ! command -v gpg2 >/dev/null 2>&1; then
		warn "gpg is not on PATH. pass needs GnuPG (gpg or gpg2) to decrypt entries."
	fi
}

main "$@"
