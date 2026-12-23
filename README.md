# try-rs — Blood port

> **A blazing fast, Blood-based workspace manager for your temporary experiments.**

`try-rs` keeps throwaway projects in one dedicated tries directory
(default: `~/work/tries`) instead of scattering `test1`, `new-test`, and
`final-test` across your disk. Create a folder, jump back to it later with
fuzzy search, clone a repo or a pull request straight into place, and clean
up when you're done — all from a fast terminal UI.

This is a personal fork ([Crqptx/try-rs](https://github.com/Crqptx/try-rs))
of [tassiovirginio/try-rs](https://github.com/tassiovirginio/try-rs), rewritten
in [Blood](https://blood-lang.org) as a single Blood package at the repo root.
The original Rust implementation is preserved on the
[`original`](https://github.com/Crqptx/try-rs/tree/original) branch.

## Quick start

```bash
# 1. Build (size-optimized release)
blood build --release --opt=z --lto=full -o try-rs-blood.exe

# 2. Put the binary on your PATH as `try-rs`, then install shell integration
try-rs --setup bash        # or: fish · zsh · powershell · nu

# 3. Go
try-rs my-experiment       # create (or jump to) an experiment
try-rs                     # open the TUI and fuzzy-pick a folder
```

A [Nerd Font](https://www.nerdfonts.com/) is recommended for folder icons.

## Features

| Feature | Description |
| :--- | :--- |
| **Native binary** | One compiled executable, no interpreter — fast startup. |
| **Rich TUI** | Folder list with an optional right panel: disk space, content preview, and a key legend. |
| **Fuzzy search** | Type to filter; smart matching finds old experiments instantly. |
| **Auto-dating** | Optional date prefix (`apply_date_prefix = true`): `2026-12-08 rust-test`. |
| **Git integration** | Clone URLs (`try-rs <url>`), check out pull requests, create worktrees (`-w`). |
| **Editor integration** | Open an experiment in your editor with `Ctrl+E`. |
| **29 themes** | Switch at runtime with `Ctrl+T`, or set a default in config. |
| **Safe cleanup** | Delete (`Ctrl+D`, with confirmation) and rename (`Ctrl+R`) from the TUI. |
| **Tabs & moving** | Multiple tries directories as tabs; move folders between them with `Alt+M`. |
| **Multi-shell** | Fish, Zsh, Bash, PowerShell, and Nushell — with dynamic tab completion. |
| **Configurable** | `config.toml` + environment variables; see [Configuration](#configuration). |

## Building from source

Prerequisite: the Blood toolchain (`blood` on your `PATH`).

| Command | What it does |
| :--- | :--- |
| `blood check` | Type-check the package |
| `blood test` | Run the test suite (`tests.blood`) |
| `blood build --release --opt=z --lto=full -o try-rs-blood.exe` | Size-optimized release build (recommended; the default release build is ~26% larger) |
| `blood guide` | Blood syntax/laws reference |
| `blood guide std` | Typed stdlib signatures |
| `blood guide list` | All guide topics |

The package manifest is [`package.blood`](package.blood): entry point
`try_rs.main`, depending on Blood's built-in `tui`, `toml`, and `fuzzy`
packages.

## Shell setup

Since `try-rs` must change your shell's directory, it installs a small
wrapper function:

```bash
try-rs --setup <shell>          # fish · zsh · bash · powershell · nu
try-rs --setup-stdout <shell>   # print the integration script (manual/home-manager setups)
try-rs --setup-clear            # remove integration for all installed shells
try-rs --completions <shell>    # completion script only (setup already embeds it)
```

- On Windows the shell is detected from `$SHELL`, falling back to PowerShell; `cmd.exe` is not supported.
- Fish users can bind the inline picker to `Ctrl+T` and size it with `TRY_RS_PICKER_HEIGHT` (default: `18`):

```fish
bind \ct try-rs-picker
bind -M insert \ct try-rs-picker
set -Ux TRY_RS_PICKER_HEIGHT 22
```

## Usage

```
try-rs [OPTIONS] [NAME_OR_URL] [DESTINATION] [WORDS]...
```

| Command | Description |
| :--- | :--- |
| `try-rs` | Open the TUI |
| `try-rs <name>` | Create (or jump to) a named experiment |
| `try-rs <word> <word> ...` | Multi-word name, joined with `name_separator` |
| `try-rs <git-url>` | Clone into the tries folder (shallow by default) |
| `try-rs <git-url> <name>` | Clone into a specific folder name |
| `try-rs <github-pr-url>` | Clone the repo and check out the pull request |
| `try-rs -f <url>` / `--full-clone` | Full clone instead of shallow |
| `try-rs -w <name>` / `--worktree <name>` | Create a git worktree from the current repository |
| `try-rs --inline-picker [--inline-height <n>]` | Non-fullscreen picker |
| `try-rs --show-preview` / `--hide-disk` … | Show/hide right-panel sections (`disk`, `preview`, `legend`, `right-panel`) |
| `try-rs --version` / `--help` | Show version / help |

### TUI key bindings

| Key | Action |
| :--- | :--- |
| Type | Filter the list (fuzzy search) |
| `↑` `↓` | Navigate |
| `←` `→` | Switch tabs (multiple tries directories) |
| `Enter` | Select — or create, if no folder matches |
| `Ctrl+U` | Clear the search box |
| `Ctrl+D` | Delete the selected folder (confirmation popup) |
| `Ctrl+R` | Rename the selected folder |
| `Ctrl+E` | Open in editor |
| `Ctrl+T` | Theme selector |
| `Ctrl+A` | About popup |
| `Alt+M` | Move folder to another directory |
| `Alt+P` | Toggle the right panel |
| `Esc` / `Ctrl+C` | Cancel / quit |

## Configuration

Precedence: **CLI > environment > `config.toml` > defaults** (`~/work/tries`).

Config file location:

| Platform | Directory |
| :--- | :--- |
| Linux | `$XDG_CONFIG_HOME/try-rs/` or `~/.config/try-rs/` |
| macOS | `~/Library/Application Support/try-rs/` |
| Windows | `%APPDATA%\try-rs\` |

Example `config.toml`:

```toml
# config.toml
tries_paths = ["~/Development/playground", "~/Experiments"]
# or a single path:  tries_path = "~/Development/playground"

theme = "Catppuccin Mocha"      # default theme (unknown names fall back to Default)
editor = "code"                 # optional: code, nvim, hx, ...
apply_date_prefix = true        # prefix names with the date (default: false)
date_prefix_format = "%Y-%m-%d" # strftime-style format (default: %Y-%m-%d)
name_separator = "-"            # between date and name, and between words (default: " ")
transparent_background = true   # inherit the terminal background (default: true)

right_panel_width = 25
show_right_panel = true
show_disk = true
show_preview = true
show_legend = true
```

Built-in themes: Default · Catppuccin Mocha · Catppuccin Macchiato · Dracula ·
JetBrains Darcula · Gruvbox Dark · Nord · Tokyo Night · One Dark Pro ·
Everforest · SynthWave '84 · OLED True Black · Silver Gray · Black & White ·
Matrix · Tron · Monokai Pro · Solarized Dark · Night Owl · Gruvbox Material ·
Zenburn · Solarized Light · Monokai Pro Light · Light Owl · Cyberpunk · Paper ·
Hacker · Ubuntu · Man Page

Environment variables:

| Variable | Description |
| :--- | :--- |
| `TRY_PATH` | Overrides the tries path(s) (comma-separated for multiple) |
| `TRY_CONFIG_DIR` | Overrides the configuration directory |
| `TRY_CONFIG` | Overrides the config file name (default: `config.toml`) |
| `XDG_CONFIG_HOME` | Base config directory (Linux) |
| `VISUAL` / `EDITOR` | Editor, if not set in `config.toml` |

## Project structure

| File | Role |
| :--- | :--- |
| [`main.blood`](main.blood) | Entry point (`try_rs.main`): CLI parsing, commands, output |
| [`tui.blood`](tui.blood) | Terminal UI: list, right panel, popups, key handling |
| [`config.blood`](config.blood) | `config.toml` loading/merging, path resolution |
| [`shell.blood`](shell.blood) | Shell detection, `--setup` integration, path quoting |
| [`themes.blood`](themes.blood) | The 29 built-in themes |
| [`utils.blood`](utils.blood) | Paths, name handling, git/URL helpers |
| [`tests.blood`](tests.blood) | Test suite (run with `blood test`) |
| [`package.blood`](package.blood) | Package manifest (deps: `tui`, `toml`, `fuzzy`) |

## Development

Blood packages auto-sync on check/test, so after edits just run:

```bash
blood check && blood test
```

`tests.blood` covers the pure helpers — repo-name extraction, pull-request
URL parsing, name separators, shell quoting, and shell detection hints among
them. See [`AGENTS.md`](AGENTS.md) for maintainer notes.

## Branches

| Branch | Contents |
| :--- | :--- |
| `main` | The Blood port (this branch) |
| `original` | The Rust implementation, preserved at v1.7.20 (`7bab3db`) |

## License

[MIT](LICENSE) — based on the upstream project by
[Tássio Virgínio](https://github.com/tassiovirginio/try-rs). Personal fork; no
upstream PRs or published releases from this repo.
