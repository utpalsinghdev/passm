# Contributing to passm

Thanks for helping. Bug reports, feature ideas, and pull requests are all welcome.

## Build, run, and test

Install Rust with [rustup](https://rustup.rs). The Cargo workspace root is the repository root, and its only member, `apps/tui`, builds the `passm` binary. Cargo fetches dependencies on the first build.

Run passm from source:

```sh
cargo run -p passm
```

passm is a terminal app, so there is no dev server. To avoid touching your real passwords, point it at a test store:

```sh
PASSWORD_STORE_DIR=/tmp/passm-test-store cargo run -p passm
```

Run these before every commit. CI runs the same four commands on every pull request:

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

If you change `install.sh`, also run `sh -n install.sh`.

## Report a bug or suggest a feature

Open a [GitHub issue](https://github.com/utpalsinghdev/passm/issues). Search existing issues first.

For a bug, include:

- the passm release or commit you are running, and your operating system;
- the steps that reproduce it;
- what you expected and what happened instead.

Never paste passwords, secret keys, or decrypted store contents into an issue. Use made-up entries.

For a feature, describe the problem it solves and how you would use it.

## Pick up an issue

1. Comment on the issue and ask to be assigned. Wait for a reply before starting, so two people don't work on the same thing.
2. Fork the repository and create a branch from `main`, for example `fix/copy-freeze` or `feat/import-csv`.
3. Make the change, run the four checks above, and open a pull request against `main`.

## Pull requests

- Keep each pull request to one issue or one change.
- Use [Conventional Commits](https://www.conventionalcommits.org) for commit messages and the pull request title: `type(scope): description`, with a lowercase type, an imperative description, and no trailing period. For example, `fix(tui): prevent copy and search freezes`.
- Keep each commit focused on one purpose.
- In the description, explain the problem, what changed, and how you tested it. Add `Closes #N` when the pull request resolves an issue. Include a screenshot for visible UI changes, using a test store.
- Make sure CI passes.

## Code style

- `cargo fmt` formats the code, and `cargo clippy` must pass with no warnings.
- Source files under `apps/tui/src` must not contain comments or doc comments. Put explanations in `docs/` instead.
- `docs/` explains how the app works and why. Read the relevant page before changing a module, and update it in the same pull request.
- Add or update tests for behavior you change.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
