# AGENTS.md

Personal fork (`Crqptx/try-rs`, branch `main`) of `tassiovirginio/try-rs`:
a TUI/CLI workspace manager for temporary experiments, rewritten in Blood.
`try-rs [name]` jumps to (or creates) a folder under a tries directory;
`--setup <shell>` installs shell integration so the `cd` lands in your shell.
Owner/author: Justin... <crqptx@gmail.com> (see `LICENSE` for upstream).

## Layout

Single Blood package at the repo root (`package.blood`, entry `try_rs.main`):

| File | Role |
| :--- | :--- |
| `main.blood` | Entry point: CLI parsing, commands, output |
| `tui.blood` | Terminal UI: list, right panel, popups, keys |
| `config.blood` | `config.toml` loading/merging, path resolution |
| `shell.blood` | Shell detection, `--setup` integration, quoting (**security-sensitive:** paths flow into shell `cd`/editor commands — keep `quote_shell_path` coverage) |
| `themes.blood` | The 29 built-in themes |
| `utils.blood` | Paths, name handling, git/URL helpers |
| `tests.blood` | Test suite (9 tests) |

## Commands

```bash
blood guide               # syntax/laws; `blood guide std`, `blood guide list` for more
blood check               # type-check (auto-syncs disk)
blood test                # run tests.blood (auto-syncs disk)
blood build --release --opt=z --lto=full -o try-rs-blood.exe   # size-optimized release (default release is ~26% larger)
```

Run `blood check` and `blood test` after edits; every fixed bug class lands
a regression test in `tests.blood` in the same commit.

## Branch model

- `main` — the Blood port (this branch); the default branch.
- `original` — the Rust implementation, preserved at v1.7.20 (`7bab3db`).
  Do not develop on it; it exists so the pre-port code stays reachable.
- Remotes: `origin` = `Crqptx/try-rs`, `upstream` = `tassiovirginio/try-rs`.
  **Personal use only: no upstream PRs, no publishing.** Push `main` to
  `origin` only — never push to `upstream`.
- Commit format: `fork: <summary>`.

## Notes

- Config precedence: CLI > env (`TRY_PATH`, `TRY_CONFIG_DIR`, `TRY_CONFIG`,
  `VISUAL`, `EDITOR`) > `config.toml` > defaults (`~/work/tries`).
  `tries_paths` persists as a TOML array (comma-safe); singular
  `tries_path` and legacy comma-joined values still load.
- Windows: shell detection inspects `$SHELL` first (fish/zsh/bash/nu by
  exact file stem), falling back to PowerShell. `cmd.exe` is not supported.
- `.blood/`, `*.exe` and other build artifacts are gitignored — never commit
  them. Source files stay LF (`* text=auto eol=lf`).
- `VERSION` in `main.blood` is the user-facing version (`--version`);
  `package.blood` carries the package version. Keep them in step on bumps.
