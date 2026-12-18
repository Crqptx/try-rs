# Changelog — fork divergence from upstream

Upstream history remains the source of truth for everything up to v1.7.17
(`tassiovirginio/try-rs` tags). This file records only what this fork
(`Crqptx/try-rs`) adds on top.

## 1.7.20 (fork, 2026-12-18)

- **Performance**: `--setup*`, `--completions` and `--setup-clear` now
  short-circuit before loading configuration (≈5 ms / 17–20% faster per
  invocation); integration tests run the prebuilt test binary instead of
  `cargo run` (13.75 s → 9.88 s, −28%).
- **Correctness**: `name_separator` is normalized to a supported separator
  (one of ` -_.`), fixing date-prefix extraction/idempotence for arbitrary
  values; PR URL/repo-name `.git` handling is case-insensitive; rename
  validation rejects drive prefixes on Windows (`is_valid_folder_name`);
  duplicate tries paths are deduped via `dedupe_paths`.
- **Cleanup & tests**: `themes.rs` shrunk 1219 → 479 lines via palette/theme
  macros (golden-verified byte-identical output across all 29 themes); shared
  `test/common` tempdir helper replaces five copies; seven new seeded
  property tests cover separators, URL casing, config round-trips, folder
  name escapes, path dedupe, and POSIX shell quoting through real bash/sh.

## 1.7.19 (fork, 2026-12-08)

- **Code-audit fixes**: multi-match selections no longer silently pick the
  first filesystem-order match; PR URLs derive the repo folder name so
  existing clones match; `TRY_PATH` is split and tilde-expanded like config
  paths; editor precedence matches the docs (env wins); custom date formats
  fall back when unparseable; symlink/junction folders appear in the TUI;
  locked/dirty worktree deletes escalate `--force` and report fuller errors;
  rename rejects path separators and handles case-only renames via a temp
  intermediate; cross-volume moves copy when rename cannot; deleting the
  current folder is refused; `current_entries` refreshes on tab switch and
  rename; exact-match checks display names; TUI config saves honour
  `TRY_CONFIG_DIR`/`XDG_CONFIG_HOME`; setup prompt accepts `yes`.
- **Config schema**: `tries_paths` persists as a TOML array (comma-containing
  paths survive save/reload; legacy comma-joined strings still load) and
  `save_config` takes `&Config`.
- **Performance**: TUI scan is one `read_dir` per entry (child names decide
  marker flags) instead of eleven stats — ~4× faster startup scan at 2000
  entries; folder-size walks are cancellable and cached per tab; list items
  are built only for the visible window; fish configured-check no longer
  spawns `fish` per launch; Windows free-space is reported via
  `GetDiskFreeSpaceExW` instead of "N/A".
- Shell integration: stale-marker repair when appending to RC files,
  exact file-stem shell detection on Windows, `where`-based installed-shell
  checks, completion scripts preserve spaces in tries paths.
- Tests: scratch moved from `%TEMP%` to `~/work/testing`
  (`TRY_RS_TEST_DIR` overrides) and the unmaintained `tempdir` crate replaced
  with `tempfile` 3.27, whose Windows cleanup handles read-only git fixtures
  — test folders no longer leak into the real tries directory or `%TEMP%`.
- Dependencies updated to latest compatible: anyhow 1.0.105, chrono 0.4.45,
  clap 4.6.10, dirs 7.0.0, ratatui 0.30.2, serde 1.0.229, toml 1.2.3,
  libc 0.2.191; lockfile refreshed. Package author set to the fork owner.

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
