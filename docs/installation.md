# Installation

On Linux or macOS, run this as your normal user:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh
```

The installer configures PATH and opens passm directly, even when its script came through a pipe. For a new store without a secret key, it first opens GnuPG's key-creation prompts. Identity, passphrase, administrator authorization, and store recipient choices remain interactive; you do not need separate shell commands. Without an interactive terminal it installs only and does not create keys.

The installer downloads the latest published release for x86_64 or ARM64 Linux/macOS, verifies its SHA-256 sidecar, and installs `passm` in `~/.local/bin`. It installs missing runtime dependencies (`pass`, GnuPG, Git and Vim), download tools and CA certificates with the system package manager. Prebuilt installation does not need Rust. If curl itself is missing, install it with your package manager first, or obtain this script through a repository checkout.

Linux supports apt, dnf, pacman, zypper and apk. Linux release binaries require glibc; Alpine and other musl systems must use source mode. Package repositories must already be configured. Dependency installation changes system packages and may ask for administrator authorization through a visible sudo prompt. The installer never reads or stores your password. In an unattended environment, provision dependencies or sudo permissions beforehand. Package-manager failures stop installation.

macOS uses [Homebrew](https://brew.sh) to install missing dependencies. The script finds Homebrew in its standard Intel or Apple Silicon location even when it is not on PATH. If absent, it downloads and runs Homebrew's official installer, which may request administrator authorization. Run passm's installer as your normal user, not root. Source builds also require Apple's Command Line Tools. The installer opens their standard installation prompt if needed and waits up to ten minutes before continuing automatically.

Choose a specific release or destination:

```sh
sh install.sh --version v0.1.0 --install-dir "$HOME/.local/bin"
```

`PASSM_VERSION` and `PASSM_INSTALL_DIR` provide the same defaults. The destination must be absolute and writable. Installation replaces the `passm` executable and adds its directory to your shell startup files when needed. Bash uses `.bashrc` and its login profile; Zsh uses `.zshrc`; Fish uses `config.fish`; other shells use `.profile`. On macOS it also preserves the Homebrew executable paths for future terminals. Existing file contents are retained and the same PATH line is not appended twice. The installer launches through the absolute executable path, so the current shell does not need to be restarted.

For automation, pass `--no-start` to skip key creation and launching, and `--no-path` to leave shell startup files unchanged. These can also be used with the piped command, for example `curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh -s -- --no-start --no-path`.

## Build from source

If no release has been published, an asset is unavailable, or your Linux system uses musl, select source mode explicitly:

```sh
sh install.sh --source
# Build a particular published tag instead of main:
sh install.sh --source --version v0.1.0
```

Source mode clones the upstream repository into a temporary directory and runs `cargo build --release --locked -p passm` with a temporary target directory and the host target. It builds `main` unless a version is supplied; it does not use or change your local checkout. To build an unreleased branch or tag, use `--ref <name>` instead. This selects source mode automatically and cannot be combined with `--version`. It installs missing platform compiler tools automatically. If Cargo is unavailable, it downloads the official [rustup](https://rustup.rs) installer over HTTPS and installs stable Rust with the minimal profile in your user account. This requires network access to GitHub, Rust distribution servers and the Cargo registry. An existing Rust toolchain is used as-is; update it with `rustup update stable` if the build reports an old compiler.

Release download or checksum failure never triggers an automatic source build. A checksum protects against damaged downloads; the archive and checksum share the same GitHub release trust boundary. No release signing verification is claimed. Old glibc versions may still require a local source build. Unsupported architectures stop with an error; manual source builds may work but are outside the installer support matrix.

## Set up your password store

Vim is installed for the clean editor; an existing Neovim can be selected with `PASSM_EDITOR`. Interactive installation offers GnuPG key creation only when both an initialized store and an existing secret key are absent. GnuPG asks for your identity and passphrase directly through the terminal. The installer never chooses a passphrase or weakens key protection. It then opens passm to choose the recipient and optionally enable Git history. Existing keys, initialized stores, and recipients are not replaced. You can still manage keys and initialize stores outside passm if preferred. For an existing store, import your private key and configure your store as usual. Run `passm` in a terminal. Store data and keys are preserved when reinstalling or removing the executable.

`lazygit` is optional. Install it separately if you want to use the external Git interface; the password browser and installer do not require it. On macOS use `brew install lazygit`; on Linux follow the [lazygit installation instructions](https://github.com/jesseduffield/lazygit#installation) for your distribution, since it is not in every supported distribution's default repositories.

## Windows

This shell installer does not support native Windows. Use WSL with a supported Linux distribution and install inside WSL; its GPG keys and password store live in that environment. The release workflow also produces a Windows archive, but that alone does not provide an automatic native installation of the Unix `pass` dependency. Native Windows dependency setup and operation are not covered here.

## Remove

Delete the installed executable (normally `~/.local/bin/passm`). System packages and a Rust toolchain installed during source setup remain available to other software; remove them separately with their own package managers if no longer needed.
