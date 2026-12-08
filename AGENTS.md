# AGENTS.md

Personal fork (`Crqptx/try-rs`, branch `fix/windows-shell-detection`) of
`tassiovirginio/try-rs`: a Rust TUI/CLI workspace manager for temporary
experiments. `try-rs [name]` jumps to (or creates) a folder under a tries
directory; `--setup <shell>` installs shell integration so the `cd` lands in
your shell. Owner/author: Justin... <crqptx@gmail.com> (see `Cargo.toml`).

## Setup commands

```bash
cargo test                          # full suite: 244 tests (unit + integration + invariants)
cargo clippy --all-targets          # must stay at zero warnings (see deliberate allows below)
cargo fmt --check                   # formatting gate (CI runs fmt + clippy -D warnings)
cargo install --path . --force      # install THIS checkout to ~/.cargo/bin/try-rs.exe
try-rs --setup bash                 # (re)write bash integration + .bashrc source line
```

- Single test: `cargo test --test integration_test <name> -- --exact --nocapture`
  (integration tests spawn `cargo run` and real shells; slow, ~15 s full file).
- Installed binary on this machine is built from this checkout;
  `try-rs --version` must match `Cargo.toml` (currently 1.7.19). After any
  `--setup` script change, re-run the matching `try-rs --setup <shell>`.

## Code style

- `cargo fmt` before committing; keep source files LF (this machine's global
  `core.autocrlf=false`).
- Clippy clean at zero warnings, except deliberate
  `#[allow(clippy::too_many_arguments)]` sites whose signatures mirror the
  persisted `Config`/constructor state — do not refactor those signatures to
  chase the lint; they exist to keep upstream merges clean.
- Edition 2024. Panics are for programming errors only where the surrounding
  code already uses them; user-facing paths return `anyhow::Result`.
- Release profile is upstream's size profile (`opt-level = "z"`, LTO, strip,
  `panic = "abort"`): measured faster-or-equal startup than `opt-level = 3`
  (19.4 ms vs 21.2 ms `--help`, 923 KB vs 1.3 MB) — do not re-litigate
  without new measurements.

## Testing instructions

- Layout: `src/{main,tui,shell,config,utils}.rs` (+ `themes.rs`),
  `test/*_test.rs` (each registered as `[[test]]` in `Cargo.toml`).
- `test/invariants_test.rs` holds seeded property tests for pure helpers
  (repo-name extraction, PR-url parsing, name separator, date-prefix
  roundtrips, `expand_path`, folder matching/size). Every fixed bug class
  lands a regression test in the same commit.
- **Test scratch goes in `~/work/testing`** via the `test_tempdir()` helper
  in each test file (override with `TRY_RS_TEST_DIR`); sources use
  `tempfile` so read-only git fixtures clean up on drop. Never write test
  artifacts into the real tries directory — tests must be hermetic and leave
  neither `~/work/tries` nor `%TEMP%` litter. Run the full suite and check
  `~/work/testing` is empty afterwards.
- `libc` is `cfg(unix)`-only (statvfs + terminal-guard tests); Windows builds
  must stay clean without it.

## Branch / upstream model

- Remotes: `origin` = `Crqptx/try-rs`, `upstream` = `tassiovirginio/try-rs`.
- `main` is the fork branch: it tracks `origin/main` and carries all
  fork-only commits (consolidated there 2026-12-08; the former
  `fix/windows-shell-detection` branch was deleted after merging). Merge
  `upstream/main` into `main` to sync (expect `shell.rs`/`main.rs`
  touchpoints).
- Versioning: the fork bumps patch after upstream merges (upstream 1.7.17 →
  fork 1.7.18 → 1.7.19). Rule: fork version = upstream patch + fork offset;
  the resulting `Cargo.toml` conflict on merge is the reminder. `flake.nix`
  derives its version from `Cargo.toml`, so it cannot drift. `CHANGELOG.md`
  records fork-only changes — update it in the same commit as a bump.
- Personal use only: **no upstream PRs, no crates.io/AUR/apt publishing.**
  Pushing `main` to `origin` is the normal sync path. The only workflow is CI
  (`.github/workflows/rust.yml`, fmt + clippy `-D warnings` gates).
  `scripts/release.sh` is the local bump/test/commit helper.
- Commit format: `fork vX.Y.Z: <summary>` for releases,
  `fork: <summary>` otherwise.

## Dependencies

- Keep floors current: `cargo update --dry-run` shows allowed bumps; apply
  `cargo update`, run the full suite + clippy, then bump the `Cargo.toml`
  floors to the tested versions. Last refresh 2026-12-08: anyhow 1.0.105,
  chrono 0.4.45, clap 4.6.10, dirs 7.0.0, ratatui 0.30.2 (crossterm 0.29),
  serde 1.0.229, toml 1.2.3, libc 0.2.191; dev-dependency tempfile 3.27
  replaced the unmaintained `tempdir` crate.

## Windows notes / gotchas

- Shell detection (`src/shell.rs`): on Windows inspect `$SHELL` first
  (fish/zsh/bash/nu, matched by exact file stem) and fall back to PowerShell
  only when unrecognised — PowerShell used to be hardcoded for every process.
- Bash integration file: `%APPDATA%\try-rs\try-rs.bash`, sourced from
  `~/.bashrc` under a `# try-rs integration` marker pointing at the guarded
  `$HOME/AppData/Roaming/...` path. If the marker ever goes stale (temp
  path), `try-rs --setup bash` repairs it; `--setup-clear` removes it.
- Windows cannot move/delete a directory that is a process working
  directory: `utils::worktree_command` runs git from the parent dir for this
  reason. Locked/dirty worktree deletes escalate `--force` in
  `remove_git_worktree`.
- Config precedence: CLI > env (`TRY_PATH`, `TRY_CONFIG_DIR`, `VISUAL`,
  `EDITOR`) > config file > defaults (`~/work/tries`). `tries_paths`
  persists as a TOML array (comma-safe); legacy comma-joined strings still
  load.
- Security: folder names and paths flow into shell `cd`/editor commands —
  keep `quote_shell_path` coverage when touching `shell.rs`; integration
  tests include injection cases (`O'Brien; $(touch INJECTED)`).
