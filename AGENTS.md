# passm

The repository does not have application code, dependencies, or a dev server yet. A fresh checkout needs no dependency setup. When you add application tooling, document its setup, dev server command, and validation commands here in the same change.

## Software factory

The factory processes GitHub issues labeled `factory`, one PR per issue. Agent definitions live in `.agents/agents/`. Only `factory/bin/job` may update job state in `factory/jobs/`. Jobs use separate worktrees under `.worktrees/`. Both directories are ignored by Git; exclude them from tools that do not read `.gitignore`.

Factory commands require Python 3.10 or later and authenticated `gh`, `claude`, and `codex` CLIs. Verify the local setup from the repo root:

```bash
python3 -m json.tool factory/config.json >/dev/null
factory/bin/agent --help
factory/bin/dashboard --help
```

Use `factory/bin/job queue` to inspect the GitHub queue. In Pi, use `/skill:factory run` only when authorized to process the queue. The upstream workflow can push branches, open PRs, and merge approved changes. Obtain authorization before publishing or merging; installing the factory does not authorize running it.
