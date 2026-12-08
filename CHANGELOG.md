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
