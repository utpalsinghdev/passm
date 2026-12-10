<p align="center">
  <img src="assets/icon.svg" width="72" height="72" alt="">
</p>

<h1 align="center">passm</h1>

<p align="center">
  <strong>Your passwords. A few keystrokes away.</strong><br>
  A keyboard-first terminal app for your Unix <code>pass</code> store.<br>
  Find a password, copy a code, and get back to work.
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#make-yourself-at-home">Keyboard controls</a> ·
  <a href="docs/workflows.md">Guide</a> ·
  <a href="https://github.com/utpalsinghdev/passm/releases">Releases</a>
</p>

![passm's terminal picker showing example passwords, authenticators, and encrypted files alongside keyboard actions](assets/terminal.png)

<p align="center"><sub>The terminal interface, with fictional entries. Secret contents stay out of the picker.</sub></p>

## A small app for the things you reach for every day

- **Find it fast.** Fuzzy search across your store, with recent and frequently copied entries ranked first. Prefer folders? Switch views with a shortcut.
- **Passwords, codes, and files.** Copy a password or a current TOTP code with `Enter`. Store encrypted files and export them when needed.
- **Keep your existing store.** Standard `pass` files and GPG keys. Open an existing store, or use guided setup to choose a key and initialize a new one.
- **Manage without leaving the terminal.** Generate, edit, rename, move, and rotate passwords. Recover committed revisions, or open the store in LazyGit.

## Install

On Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh
```

The installer downloads a prebuilt release, verifies its SHA-256 checksum, installs missing dependencies, configures PATH, and opens passm. No Rust toolchain needed. For a new store without a secret key, it opens GnuPG's key-creation prompts before guided setup. Existing stores and keys are preserved.

After installation, launch it any time:

```sh
passm
```

Use `PASSWORD_STORE_DIR` to choose a store other than `~/.password-store`.

<details>
<summary><strong>Installation options and other platforms</strong></summary>

Install a specific release:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | PASSM_VERSION=v0.2.0 sh
```

Choose an installation directory:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | PASSM_INSTALL_DIR=/usr/local/bin sh
```

Install without onboarding or shell startup changes:

```sh
curl -fsSL https://raw.githubusercontent.com/utpalsinghdev/passm/main/install.sh | sh -s -- --no-start --no-path
```

The script installs only missing `pass`, GnuPG, Git, Nano, and download dependencies through your platform's package manager, then checks the release archive against its SHA-256 checksum before installing. On Ubuntu/Debian it skips recommended packages. Administrator authorization may be required for system packages. Prebuilt releases are the default and need neither Rust nor compiler tools. Successful package output is hidden; add `--verbose` to see it. Failures show the captured output.

On macOS, missing Homebrew is installed through its official installer. If a new store needs a GPG key, the installer opens GnuPG's identity and passphrase prompts, then starts passm to choose a recipient and enable Git history. Existing stores and keys are preserved. No separate setup commands are needed. Set `PASSWORD_STORE_DIR` to use a different location.

To build from source, run `sh install.sh --source` from a downloaded copy of the installer. It handles missing compiler tools and Rust. Alpine and other musl systems require source mode.

On Windows, run the installer inside **WSL** for automatic Unix dependency setup. Native Windows archives are available on the [Releases page](https://github.com/utpalsinghdev/passm/releases), but the archive alone does not install `pass` or GnuPG.

See [installation details](docs/installation.md) for supported systems and all options.

</details>

Check for a new stable release with `passm --check-update`, or install it with `passm --update`. Restart passm after updating. Checks run only when requested; see [update details](docs/installation.md#update-an-installed-release).

## Make yourself at home

Type part of an entry's name, select it, and press `Enter`. A successful password or code copy exits passm. File entries open an export form.

| Key | Action |
| --- | --- |
| Type, then `Enter` | Search and copy |
| `Ctrl+T` | Switch between the flat picker and folders |
| `Ctrl+A` | Add a password, generated password, authenticator, or encrypted file |
| `Ctrl+E` | Edit, rename, move, export, rotate, or restore an entry |
| `Ctrl+G` | Open the store in LazyGit, if installed |
| `Ctrl+S` | Switch between smart and alphabetical sorting |
| `Ctrl+O` | Show the selected entry's full name |
| `Ctrl+U` | Update to a newer stable release, exit, then restart passm |
| `F1` | Open keyboard help |
| `Esc` | Clear the query, go back, or quit |

The clipboard stays set until you copy something else; passm does not clear it after a delay. Rotation changes the stored password only; you still need to change it on the website. Export writes a decrypted file. Revision recovery requires an earlier committed value and its decryption key.

See the [workflow guide](docs/workflows.md) for setup, navigation, and recovery.

## Go deeper

| Guide | What you'll find |
| --- | --- |
| [Workflows](docs/workflows.md) | First run, everyday use, and keyboard navigation |
| [Store format](docs/store.md) | Entry types, encryption, editing, and recovery |
| [Clipboard](docs/clipboard.md) | Clipboard lifetime and authenticator import |
| [Search and ranking](docs/search-and-ranking.md) | Fuzzy matching and smart sorting |
| [Architecture](docs/architecture.md) | How the Rust application fits together |

## Develop

Install [Rust](https://rustup.rs), then run:

```sh
cargo run -p passm
```

Before committing:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Installer changes also need `sh -n install.sh`. See [releases](docs/release.md) for the release process.

## Contributing

Bug reports, feature ideas, and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test, report issues, and pick one up.

## License

passm is released under the [MIT License](LICENSE).
