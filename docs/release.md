# Releases

A release is a pushed `vX.Y.Z` tag. The release workflow (`.github/workflows/release.yml`) builds passm for every supported target and attaches the archives to the GitHub Release for that tag. `install.sh` at the repo root downloads those archives.

CI (`.github/workflows/ci.yml`) runs the four validation commands from `AGENTS.md` on every pull request and on every push to `main`. It runs on Linux only, so the release workflow is the first build on macOS and Windows.

## Cut a release

1. Set `version` in `apps/tui/Cargo.toml` to the new version, for example `0.2.0`.
2. Run the validation commands. The build updates `Cargo.lock`.

   ```bash
   cargo build --workspace
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo fmt --all -- --check
   ```

3. Commit both files and merge the change to `main`.

   ```bash
   git add apps/tui/Cargo.toml Cargo.lock
   git commit -m "chore: release v0.2.0"
   ```

4. Tag the release commit on `main` and push the tag. The tag must match the version in `Cargo.toml`; the workflow doesn't check it.

   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```

## What the workflow builds

Each target builds with `cargo build --release --locked -p passm --target <target>` on its own runner:

| Target | Runner |
| --- | --- |
| `x86_64-unknown-linux-gnu` | `ubuntu-latest` |
| `aarch64-unknown-linux-gnu` | `ubuntu-24.04-arm` |
| `aarch64-apple-darwin` | `macos-latest` |
| `x86_64-apple-darwin` | `macos-latest`, cross-compiled |
| `x86_64-pc-windows-msvc` | `windows-latest` |

Each build produces one archive named after the tag as pushed:

- Linux and macOS: `passm-<tag>-<target>.tar.gz`
- Windows: `passm-<tag>-x86_64-pc-windows-msvc.zip`

The archive holds one directory, `passm-<tag>-<target>/`, with the `passm` binary (`passm.exe` on Windows), `README.md`, and any `LICENSE*` file at the repo root.

Next to each archive is `<archive>.sha256`, one line in `sha256sum` format: `<hash>  <archive file name>`.

The release job runs only after every build succeeds, so a failed target publishes nothing. It creates the GitHub Release with all ten files, or replaces the files on a release that already exists.

## Check a release

Open the tag on the [Releases page](https://github.com/utpalsinghdev/passm/releases) and confirm it lists five archives and five `.sha256` files. To verify a download, keep both files in one directory and run:

```bash
sha256sum -c passm-v0.2.0-x86_64-unknown-linux-gnu.tar.gz.sha256
```

On macOS, use `shasum -a 256 -c` instead.

## Re-run a failed release

Open the failed **Release** run on the repository's Actions tab and choose **Re-run all jobs** after fixing the cause, such as a runner outage. A re-run rebuilds every target and replaces the release's existing files, so it doesn't fail on assets from an earlier attempt.

If the fix needs a code change, delete the tag, commit the fix to `main`, then tag the new commit and push the tag again:

```bash
git push origin :refs/tags/v0.2.0
git tag -d v0.2.0
git tag v0.2.0
git push origin v0.2.0
```

If the failed run already created the release, delete it first with `gh release delete v0.2.0`.
