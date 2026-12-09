<img src="assets/icon.svg" width="64" height="64" alt="">

# passm

A keyboard-first terminal password manager for the standard Unix `pass` store. Run `passm`, type to find an entry, and press `Enter` to copy its password or current authenticator code. Browse folders, manage entries, and recover committed revisions without leaving the application.

The clipboard stays set until you copy something else. passm does not clear it after a delay the way `pass -c` does.

## Install

On Linux and macOS, this command installs dependencies, configures your shell's PATH, and opens passm:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh
```

Install a specific version:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | PASSM_VERSION=v0.2.0 sh
```

Install to another directory:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | PASSM_INSTALL_DIR=/usr/local/bin sh
```

The script installs missing `pass`, GnuPG, Git, Vim, and download dependencies through your platform's package manager, then checks the release archive against its SHA-256 checksum before installing. Administrator authorization may be required for system packages. Rust is not needed for prebuilt installation.

On macOS, missing Homebrew is installed through its official installer. If a new store needs a GPG key, the installer opens GnuPG's identity and passphrase prompts, then starts passm to choose a recipient and enable Git history. Existing stores and keys are preserved. No separate setup commands are needed. Set `PASSWORD_STORE_DIR` to use a different location.

To try the updated application before its next release, install this development branch in one command:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/feat/tui-workflow/install.sh | sh -s -- --ref feat/tui-workflow
```

The branch command builds from source and handles missing Rust and compiler tools automatically. It does not publish a release.

To build from source explicitly, run `sh install.sh --source` from a downloaded copy of the installer. It handles missing compiler tools and Rust. For unattended installation, add `--no-start`; add `--no-path` to leave shell startup files unchanged. See [installation details](docs/installation.md) for supported systems and options.

On Windows, use the installer inside WSL for automatic Unix dependency setup. Native Windows archives are available on the [Releases page](https://github.com/utpalsinghdev/passm/releases), but installing the archive alone does not install `pass` or GnuPG.

Check for a new stable release with `passm --check-update`, or install it with `passm --update`. Restart passm after updating. Checks run only when requested; see [update details](docs/installation.md#update-an-installed-release).

## Use

| Key | Action |
| --- | --- |
| Type, then `Enter` | Search and copy the selected entry; files open an export form |
| `Ctrl+T` | Switch between the flat picker and folders |
| `Ctrl+A` | Add a password, generated password, authenticator, or encrypted file |
| `Ctrl+E` | Edit, rename, move, export, rotate, or restore an entry |
| `Ctrl+G` | Open the store in LazyGit, if installed |
| `Ctrl+S` | Switch between smart and alphabetical sorting |
| `Ctrl+U` | Update to a newer stable release, exit, then restart passm |
| `F1` | Open keyboard help |
| `Esc` | Clear the query, go back, or quit |

Rotation changes the stored password only, not the password on the website. Export writes a decrypted file. Names and types are visible in the picker; secret contents are not previewed.

See [workflows](docs/workflows.md) for setup, navigation, and recovery.

## Develop

Install Rust, then run `cargo run -p passm`. Validate with `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo fmt --all -- --check`. Installer changes also need `sh -n install.sh`.
