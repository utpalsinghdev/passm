# passm

passm is a terminal password manager for the standard Unix `pass` store, written in Rust with Cursive. The Cargo workspace root is the repository root, and the only member is `apps/tui`, which builds the `passm` binary. `docs/` explains how the app works and why. Read it before changing a module, and update it in the same change.

### Setup

Install the Rust toolchain with [rustup](https://rustup.rs). Cargo fetches the crates on the first build, so a fresh checkout needs no other setup step. The installer handles `pass`, GPG, Git, and Nano dependencies on supported systems. Run `passm` to open an existing store or choose a GPG key for a new one. Interactive installation opens GnuPG key-creation prompts when a new store has no secret key, then launches passm. Use `--no-start --no-path` for installation without onboarding or shell startup changes. `--ref <branch>` builds unreleased code with automatic toolchain setup. Source development needs Rust; installation details are in `docs/installation.md`.

### Run

```bash
cargo run -p passm
```

passm is a terminal app, so there is no dev server. Use `PASSWORD_STORE_DIR` to point it at a test store.

### Validate

Run all four before you commit:

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

`.github/workflows/ci.yml` runs the same four commands on pull requests and on pushes to `main`. When you change `install.sh`, also run `sh -n install.sh`. [docs/release.md](docs/release.md) explains how to cut a release.

Source files under `apps/tui/src` must not contain comments or doc comments. Put explanations in `docs/`.

## Software factory

The factory processes GitHub issues labeled `factory`, one PR per issue. Agent definitions live in `.agents/agents/`. Only `factory/bin/job` may update job state in `factory/jobs/`. Jobs use separate worktrees under `.worktrees/`. Both directories are ignored by Git; exclude them from tools that do not read `.gitignore`.

Factory commands require Python 3.10 or later and authenticated `gh`. In T3 Code, the factory runs native Claude and Codex child tasks using the [T3 runner](.agents/skills/factory/t3.md). Outside T3 Code, it requires authenticated `claude` and `codex` CLIs. Verify the local setup from the repo root:

```bash
python3 -m json.tool factory/config.json >/dev/null
factory/bin/agent --help
factory/bin/dashboard --help
```

Use `factory/bin/job queue` to inspect the GitHub queue. In T3 Code, ask the current thread to run the factory using `.agents/skills/factory/SKILL.md`. In terminal Pi, use `/skill:factory run`. Only process the queue when authorized. Obtain authorization before publishing or merging; installing the factory does not authorize running it.
