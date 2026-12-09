# Installation

On Linux or macOS, run this as your normal user:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh
```

The installer configures PATH and opens passm directly, even when its script came through a pipe. For a new store without a secret key, it first opens GnuPG's key-creation prompts. Identity, passphrase, administrator authorization, and store recipient choices remain interactive; you do not need separate shell commands. Without an interactive terminal it installs only and does not create keys.

The installer downloads the latest published release for x86_64 or ARM64 Linux/macOS, verifies its SHA-256 sidecar, and installs `passm` in `~/.local/bin`. It checks runtime dependencies (`pass`, GnuPG, Git and Nano), download tools and the Linux CA bundle, then asks the system package manager only for missing packages. On Ubuntu/Debian, apt skips recommended packages and keeps existing configuration files. Package managers may still install required transitive dependencies. Prebuilt installation is the default and needs neither Rust nor compiler tools. If curl itself is missing, install it with your package manager first, or obtain this script through a repository checkout.

Linux supports apt, dnf, pacman, zypper and apk. Linux release binaries require glibc; Alpine and other musl systems must use source mode. Package repositories must already be configured. Dependency installation changes system packages and may ask for administrator authorization through a visible sudo prompt. The installer never reads or stores your password. In an unattended environment, provision dependencies or sudo permissions beforehand. Package-manager failures stop installation before replacing the executable. Successful package-manager and source-build output stays in a private temporary log that is removed on exit. Failed commands print their captured output. Use `--verbose` to stream that output instead, for example `sh install.sh --verbose`. Sudo authorization runs before log capture; GPG and Homebrew's authorization prompts remain visible.

macOS uses [Homebrew](https://brew.sh) to install missing dependencies. The script finds Homebrew in its standard Intel or Apple Silicon location even when it is not on PATH. If absent, it downloads and runs Homebrew's official installer, which may request administrator authorization. Run passm's installer as your normal user, not root. Source builds also require Apple's Command Line Tools. The installer opens their standard installation prompt if needed and waits up to ten minutes before continuing automatically.

Choose a specific release or destination:

```sh
sh install.sh --version v0.1.0 --install-dir "$HOME/.local/bin"
```

`PASSM_VERSION` and `PASSM_INSTALL_DIR` provide the same defaults. The destination must be absolute and writable. Installation replaces the `passm` executable and adds its directory to your shell startup files when needed. Bash uses `.bashrc` and its login profile; Zsh uses `.zshrc`; Fish uses `config.fish`; other shells use `.profile`. On macOS it also preserves the Homebrew executable paths for future terminals. Existing file contents are retained and the same PATH line is not appended twice. The installer launches through the absolute executable path, so the current shell does not need to be restarted.

For automation, pass `--no-start` to skip key creation and launching, and `--no-path` to leave shell startup files unchanged. These can also be used with the piped command, for example `curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh -s -- --no-start --no-path`.

## Update an installed release

Run `passm --check-update` to check the latest stable GitHub release without changing the executable. Run `passm --update`, or press `Ctrl+U` in the picker, to install it. `passm --help` lists these commands. Startup and search never check for updates automatically.

The check compares semantic versions and refuses drafts, prereleases and downgrades. It contacts only the public GitHub release endpoint; no store names, secrets or usage history are sent. GitHub receives ordinary connection metadata and the passm version in the user agent. Checks require curl and have a 10-second connection timeout and 30-second total timeout.

Updates use the embedded installer with the checked release tag, `--update-only`, and the directory of the running executable. This mode requires an explicit release version, skips dependency installation and shell configuration, never invokes sudo, and requires curl, tar, gzip and a SHA-256 tool already on PATH. Release downloads have a 10-second connection timeout and 120-second total timeout per request. It verifies the checksum before staging a replacement beside the executable and renaming it atomically. Download, checksum and staging/permission failures preserve the existing executable. A checksum and its archive share GitHub's trust boundary; this is not signature verification.

The executable must be named `passm` and its directory must be writable by your user. For a system-managed installation, use your original installation method or ask its administrator to update it. A symlink resolves to its real executable. Source builds can update to a newer prebuilt stable release on supported Linux/macOS targets; musl installations must rebuild from source instead.

The TUI drops its terminal backend before network or installer work. Updates always exit afterward, including on failure; restart passm to use the installed version. Native Windows supports checking only, not self-replacement; use manual release installation or WSL. No updates run unattended unless you explicitly invoke the update command yourself.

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

Nano is installed as the default clean editor. Type normally, press Ctrl+O then Enter to save, and Ctrl+X to return to passm. Existing Vim or Neovim installations can be selected with `PASSM_EDITOR`; explicit `VISUAL` and `EDITOR` settings are also respected. Interactive installation offers GnuPG key creation only when both an initialized store and an existing secret key are absent. GnuPG asks for your identity and passphrase directly through the terminal. The installer never chooses a passphrase or weakens key protection. It then opens passm to choose the recipient and optionally enable Git history. Existing keys, initialized stores, and recipients are not replaced. You can still manage keys and initialize stores outside passm if preferred. For an existing store, import your private key and configure your store as usual. Run `passm` in a terminal. Store data and keys are preserved when reinstalling or removing the executable.

`lazygit` is optional. Install it separately if you want to use the external Git interface; the password browser and installer do not require it. On macOS use `brew install lazygit`; on Linux follow the [lazygit installation instructions](https://github.com/jesseduffield/lazygit#installation) for your distribution, since it is not in every supported distribution's default repositories.

## Windows

This shell installer does not support native Windows. Use WSL with a supported Linux distribution and install inside WSL; its GPG keys and password store live in that environment. The release workflow also produces a Windows archive, but that alone does not provide an automatic native installation of the Unix `pass` dependency. Native Windows dependency setup and operation are not covered here.

## Remove

Delete the installed executable (normally `~/.local/bin/passm`). System packages and a Rust toolchain installed during source setup remain available to other software; remove them separately with their own package managers if no longer needed.
