# try-rs fork — repo facts

User's fork of `tassiovirginio/try-rs` (remote `origin` = `Crqptx/try-rs`,
`upstream` = `tassiovirginio/try-rs`). A Rust TUI/CLI workspace manager for
temporary experiments (`try-rs [name]` jumps to/creates a dated folder,
`--setup <shell>` installs shell integration so the `cd` lands in your shell).

## Commands

```bash
cargo test                 # full suite (unit + integration + invariants_test)
cargo clippy --all-targets # keep at zero warnings (see deliberate allows in code)
cargo install --path . --force   # install this checkout to ~/.cargo/bin/try-rs.exe
try-rs --setup bash        # (re)write bash integration + .bashrc source line
```

Installed-binary note (this machine): the binary in `~/.cargo/bin` was built
from `work/tries/try-rs` before 2026-12-08; always reinstall from *this*
checkout (`work/archive/try-rs-fork`) so the installed version matches the
fork you are editing. `try-rs --version` should report the `Cargo.toml`
version.

## Branch / upstream model

- `main` fast-forwards to `upstream/main` only — no fork-only commits there.
- Work happens on `fix/*` branches; merge `upstream/main` into the branch to
  sync (the 2026-12-08 merge to v1.7.17 was clean; expect `shell.rs`/`main.rs`
  touchpoints).
- Version: fork bumps the patch version after merging upstream
  (upstream `1.7.17` → fork `1.7.18`). Rule for future merges: fork version =
  new upstream patch + 1 — the resulting `Cargo.toml` conflict is the reminder.
  `flake.nix` derives its version from `Cargo.toml`, so it cannot drift.
  `CHANGELOG.md` records fork-only changes.
- Personal use only: no upstream PRs, no crates.io/AUR/apt publishing. The
  only workflow left is CI (`.github/workflows/rust.yml`); install from this
  checkout with `cargo install --path .`.
- Release-profile is upstream's size profile (`opt-level = "z"`, LTO, strip):
  measured *faster or equal* in startup than `opt-level = 3` (19.4 ms vs
  21.2 ms `--help`, 923 KB vs 1.3 MB) — do not re-litigate without new data.

## Windows notes

- Shell detection (`src/shell.rs::detect_shell_type`): on Windows it inspects
  `$SHELL` first (fish/zsh/bash/nu) and only falls back to PowerShell when
  unrecognised — previously PowerShell was hardcoded for every Windows process.
- Bash integration file: `%APPDATA%\try-rs\try-rs.bash`, sourced from `~/.bashrc`
  under a `# try-rs integration` marker. If the marker line ever points at a
  stale temp path, rewrite it to the guarded `$HOME/AppData/Roaming/...` form.
- Keep source files LF (this machine's global `core.autocrlf=false`).
- `libc` is a `cfg(unix)`-only dependency (statvfs + terminal-guard tests);
  Windows builds must stay clean without it.

## Tests

`test/invariants_test.rs` holds seeded property tests (effort-free pure
helpers: repo-name extraction, PR-url parsing, name separator, date-prefix
roundtrips, `expand_path`, folder matching/size). Add new invariants there or
in the matching `*_test.rs`; every fixed bug class should land a regression
test in the same commit.
