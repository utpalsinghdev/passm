<img src="assets/icon.svg" width="64" height="64" alt="">

# passm

A terminal password manager for the standard Unix `pass` store. Run `cargo run -p passm`, type to find an entry, and press `Enter` to copy its password. The password stays on the clipboard until you copy something else. passm doesn't clear it after a delay the way `pass -c` does.

## Install

On Linux and macOS, install the latest release to `~/.local/bin`:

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

The script checks the download against its SHA-256 checksum and refuses to install when they differ. passm needs `pass` and GnuPG on `PATH` and an initialized store (`pass init <gpg-id>`).

On Windows, download `passm-<version>-x86_64-pc-windows-msvc.zip` from the [Releases page](https://github.com/utpalsinghdev/passm/releases) and put `passm.exe` on your `PATH`.
