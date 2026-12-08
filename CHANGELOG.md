# Changelog — fork divergence from upstream

Upstream history remains the source of truth for everything up to v1.7.17
(`tassiovirginio/try-rs` tags). This file records only what this fork
(`Crqptx/try-rs`) adds on top.

## 1.7.18 (fork, 2026-12-08)

- **Merged upstream through v1.7.17** (`e1141a0`): configurable name
  separator + multi-word names, shallow submodule clones, completions from
  all `tries_paths`, custom `date_prefix_format` honoured without panicking
  on invalid formats, secure shell integration + Windows workspace-operation
  fixes, fish oh-my-posh prompt refresh, canonical-path Windows navigation
  tests.
- **Windows shell detection fix** (`bb8232f`): `detect_shell_type()` inspects
  `$SHELL` on Windows (fish/zsh/bash/nu) instead of hardcoding PowerShell for
  every Windows process; PowerShell remains the unrecognised-`$SHELL`
  fallback. Pure core `detect_shell_windows()` with matrix tests.
- **Property tests** (`test/invariants_test.rs`, seeded): repo-name
  extraction, GitHub PR URL parsing, name-separator idempotence,
  date-prefix roundtrips and invalid-format fallback, tilde expansion,
  folder matching against an oracle, folder-size accounting.
- **Clippy clean**: machine-applied fixes across lib/bin/tests,
  `sort_by_key` conversions, redundant `homepage` field dropped, three
  deliberate `#[allow(clippy::too_many_arguments)]` sites (signatures mirror
  persisted config/constructor state; refactoring them would fight upstream
  merges for no user benefit).
- **`libc` is now `cfg(unix)`-only** (its uses are statvfs and the
  terminal-guard tests); Windows builds no longer compile it.
- Release profile kept at upstream's size profile after measurement:
  `opt-level = "z"` startup was faster than `opt-level = 3`
  (19.4 ms vs 21.2 ms median `--help`, 923 KB vs 1.3 MB binary).
- Removed stray empty `package-lock.json` (no tool in this repo consumes it).
- Personal-use cleanup: publishing workflows deleted (crates.io, AUR, APT,
  deb, GitHub Release assets, VHS, FUNDING) — only the CI workflow remains,
  now triggering on `fix/**` branches with fmt + clippy (`-D warnings`) gates.
  `scripts/release.sh` slimmed to local bump/test/commit (no push/tag/publish).
  `[package.metadata.deb]` dropped with the deb workflow; `flake.nix` derives
  its version from `Cargo.toml` and points its homepage at this fork.
- README accuracy pass: all 29 themes listed, config example fixed (valid
  TOML, `tries_paths` + `theme`), CLI table completed (`--setup-clear`,
  right-panel flags, `--inline-height` requirement), shallow-clone default
  and worktree semantics stated, Windows shell story corrected (detected
  from `$SHELL`, PowerShell fallback, no cmd.exe), Ctrl+R rename and
  theme-selector Space/Esc semantics documented, installation collapsed to
  this fork's local build path.
