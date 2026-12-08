# try-rs — personal fork

> **Personal fork** of [tassiovirginio/try-rs](https://github.com/tassiovirginio/try-rs), based on
> upstream **v1.7.17** (`e1141a0`) plus the changes in [CHANGELOG.md](CHANGELOG.md).
> This fork is for local use (`cargo install --path .` from this checkout) — there are no
> upstream PRs or published releases from it. Maintainer/build notes: [AGENTS.md](AGENTS.md).

A blazing fast, Rust-based workspace manager for your temporary experiments.

**try-rs** is a CLI tool designed to manage the chaos of temporary projects. Instead of cluttering your Desktop or `/tmp` with `test1`, `new-test`, and `final-test`, `try-rs` organizes them into a dedicated tries directory (with optional date-prefixed names), offering a robust TUI (Terminal User Interface) to create, navigate, and clean up your experiments.

![try-rs.gif](try-rs.gif)

## Features

| Feature                  | Description                                                                            |
| :----------------------- | :------------------------------------------------------------------------------------- |
| **Blazing Fast**         | Built in Rust, compiled to native binary. No interpreter lag.                          |
| **Rich TUI**             | Beautiful terminal interface built with [Ratatui](https://github.com/ratatui/ratatui). |
| **Fuzzy Search**         | Instantly find old experiments with smart matching.                                    |
| **Auto-Dating**          | Optional (`apply_date_prefix = true`): creates directories like `2026-12-08 rust-test` automatically. |
| **Custom Date Format**   | Configure date prefix format using chrono strings (e.g., `%Y-%m-%d`)                   |
| **Git Integration**      | Auto-clones URLs (`try-rs <url>`) and marks repos with ().                            |
| **Content Preview**      | Inspect files inside a folder before entering it.                                      |
| **Editor Integration**   | Open experiments directly in your editor (`Ctrl+E`).                                   |
| **Theming**              | Switch themes at runtime (`Ctrl+T`) or set a default in config.                        |
| **Safe Deletion**        | Delete old experiments via UI with confirmation (`Ctrl+D`).                            |
| **Folder Move**          | Move experiments to different directories within the TUI (`Alt+M`)                     |
| **Tabs**                 | Multiple workspaces in tabs (`←` `→` to switch).                                       |
| **Configurable**         | Supports XDG Base Directory (view section [Configuration](#configuration)).            |
| **Multi-Shell Support**  | Supports Fish, Zsh, Bash, PowerShell and Nushell. On Windows the shell is detected from `$SHELL`, falling back to PowerShell; `cmd.exe` is not supported. |
| **Inline Picker**        | Non-fullscreen picker; the Fish wrapper binds it to `Ctrl+T` (see setup).                  |
| **Multi-OS Support**     | Supports Linux, macOS and Windows.                                                     |
| **Shell Tab Completion** | Dynamic tab completion for directory names from your tries path.                       |
| **Icons Identification** | Supports icons identification projects (` 󰬔     `).                              |

## Installation

Personal fork — build from this checkout:

```bash
git clone https://github.com/Crqptx/try-rs.git   # or use this checkout directly
cd try-rs
cargo install --path .
try-rs --setup bash   # or fish / zsh / nu-shell / power-shell, per your shell
```

Prerequisites: a supported shell (Fish, Zsh, Bash, PowerShell or Nushell — on Windows the binary detects yours from `$SHELL` and falls back to PowerShell; `cmd.exe` is not supported) and a **Nerd Font** for icons.

On the first run, **try-rs** will detect your shell and offer to set up shell integration if it is not configured yet.

## Configuration

1. Setup the Shell Integration

Since try-rs needs to change your shell's current directory, it requires a small wrapper function.

- Fish Shell (Recommended)

```bash
try-rs --setup fish
```

(Optional) Create an alias:

```bash
alias try "try-rs"
```

To bind the inline (non-fullscreen) picker to `Ctrl+T`, append this to `~/.config/fish/config.fish`:

```fish
bind \ct try-rs-picker
bind -M insert \ct try-rs-picker
```

- Use `Ctrl+T` at the Fish prompt to open the picker and jump directly into a selected folder.
- Optional: set `TRY_RS_PICKER_HEIGHT` to control picker height in rows (default: `18`).
  ```fish
  set -Ux TRY_RS_PICKER_HEIGHT 22
  ```

- Zsh

```bash
try-rs --setup zsh
```

- Bash

```bash
try-rs --setup bash
```

- Power-shell

```bash
try-rs --setup power-shell
```

- Nushell

```bash
try-rs --setup nu-shell
```

### Shell Tab Completion

`try-rs --setup <shell>` already embeds tab completion. `--completions <shell>` is
for manual setups only (e.g. printing the script for home-manager). Note the
generated scripts resolve tries paths from `TRY_PATH`, then the config file at
`~/.config/try-rs/config.toml` or `~/.try-rs/config.toml`, then `~/work/tries` —
custom `TRY_CONFIG_DIR`/`XDG_CONFIG_HOME` locations are not detected by the
generated scripts.

### 2. Config File

The configuration file is stored in a platform-specific directory:

| Platform    | Value                                 | Example                                                    |
| :---------- | :------------------------------------ | :--------------------------------------------------------- |
| **Linux**   | `$XDG_CONFIG_HOME` or `$HOME/.config` | `/home/tassio/.config/try-rs`                      |
| **macOS**   | `$HOME/Library/Application Support`   | `/Users/tassio/Library/Application Support/try-rs` |
| **Windows** | `{FOLDERID_RoamingAppData}`           | `C:\Users\tassio\AppData\Roaming\try-rs`           |

On every platform, `$TRY_CONFIG_DIR` wins if set, then `$XDG_CONFIG_HOME/try-rs`,
then the platform config dir above, then `~/.config/try-rs` (see `config_candidates`
in `src/config.rs`).

By default, experiments are stored in `~/work/tries`. You can customize the path, choose a theme, and configure the editor. To change this, create `config.toml` in the directory shown above:

```toml
# config.toml

# Multiple paths separated by comma (tabs will appear at the bottom).
# For a single path use the singular key instead:
# tries_path = "~/Development/playground"
tries_paths = "~/Development/playground, ~/Experiments"

theme = "Catppuccin Mocha" # optional; unknown names silently fall back to Default
editor = "code" # Optional: code, nvim, hx, etc.
apply_date_prefix = true # optional, default is false
date_prefix_format = "%Y-%m-%d" # optional, default is %Y-%m-%d (chrono format string)
name_separator = "-" # optional, default is " " (separator between the date and the name, and between words)
transparent_background = true # optional, default is true (uses terminal background)
```

**Background Transparency:**

By default, try-rs uses a transparent background (inherits from your terminal). Each theme includes its own background color that will be used when `transparent_background = false`. You can control this with:

```toml
# Use theme's background color (solid background)
transparent_background = false

# Use terminal's background (transparent/inherit) - default
transparent_background = true
```

You can also resize the right panel area (disk/preview/legend):

```toml
right_panel_width = 25
```

Panel visibility can be configured in `config.toml`:

```toml
show_right_panel = true
show_disk = true
show_preview = true
show_legend = true
```

Behavior notes:

- If `show_disk`, `show_preview`, and `show_legend` are all `false`, the right panel is effectively hidden.
- If `show_right_panel = false`, individual panel sections are ignored.

**Available Themes:**

You can use any of these theme names in your configuration:

- `"Default"`
- `"Catppuccin Mocha"`
- `"Catppuccin Macchiato"`
- `"Dracula"`
- `"JetBrains Darcula"`
- `"Gruvbox Dark"`
- `"Nord"`
- `"Tokyo Night"`
- `"One Dark Pro"`
- `"Everforest"`
- `"SynthWave '84"`
- `"OLED True Black"`
- `"Silver Gray"`
- `"Black & White"`
- `"Matrix"`
- `"Tron"`
- `"Monokai Pro"`
- `"Solarized Dark"`
- `"Night Owl"`
- `"Gruvbox Material"`
- `"Zenburn"`
- `"Solarized Light"`
- `"Monokai Pro Light"`
- `"Light Owl"`
- `"Cyberpunk"`
- `"Paper"`
- `"Hacker"`
- `"Ubuntu"`
- `"Man Page"`

### 3. Environment Variables

You can also configure **try-rs** using environment variables:

| Variable            | Description                                                |
| :------------------ | :--------------------------------------------------------- |
| `TRY_PATH`          | Overrides the path where experiments are stored.           |
| `TRY_CONFIG_DIR`    | Overrides the default configuration directory.             |
| `TRY_CONFIG`        | Overrides the config filename (defaults to `config.toml`). |
| `XDG_CONFIG_HOME`   | Wins over the platform config dir on every platform.        |
| `VISUAL` / `EDITOR` | Default editor to use if not specified in `config.toml`.   |

## Usage

Simply type try-rs (or your alias) in your terminal.

### Key Bindings

| Key                                                   | Action                                                 |
| ----------------------------------------------------- | ------------------------------------------------------ |
| `Type`                                                | Filter the list (Fuzzy Search)                         |
| `↑` / `↓` / `Ctrl+K` / `Ctrl+J` / `Ctrl+P` / `Ctrl+N` | Navigate the list                                      |
| `Ctrl+U`                                              | Clear the search box                                   |
| `←` / `→`                                             | Switch tabs (when multiple workspaces configured)       |
| `Enter`                                               | Select directory (or create new if text doesn't match) |
| `Ctrl+D`                                              | Delete the selected directory (triggers popup)         |
| `Ctrl+E`                                              | Open in editor (configured in config.toml)             |
| `Ctrl+R`                                              | Rename the selected directory                          |
| `Ctrl+T`                                              | Open theme selector                                    |
| `Ctrl+A`                                              | Open about popup                                       |
| `Alt+P`                                               | Toggle right panel (disk/preview/etc)                  |
| `Alt+M`                                               | Move selected folder to another directory              |
| `Esc/Ctrl+C`                                          | Cancel / Close Popup / Exit                            |

#### Theme Selector Key Bindings

| Key                               | Action               |
| --------------------------------- | -------------------- |
| `↑` / `↓` / `j` / `k` / `n` / `p` | Navigate themes      |
| `Enter`                           | Select theme         |
| `Space`                           | Toggle transparent background (preview) |
| `Esc/Ctrl+C`                      | Restore the original theme and close    |

## Themes

You can switch between themes at runtime by pressing `Ctrl+T`. The following themes are available:

- **Default**
- **Catppuccin Mocha**
- **Catppuccin Macchiato**
- **Dracula**
- **JetBrains Darcula**
- **Gruvbox Dark**
- **Nord**
- **Tokyo Night**
- **One Dark Pro**
- **Everforest**
- **SynthWave '84**
- **OLED True Black**
- **Silver Gray**
- **Black & White**
- **Matrix**
- **Tron**
- **Monokai Pro**
- **Solarized Dark**
- **Night Owl**
- **Gruvbox Material**
- **Zenburn**
- **Solarized Light**
- **Monokai Pro Light**
- **Light Owl**
- **Cyberpunk**
- **Paper**
- **Hacker**
- **Ubuntu**
- **Man Page**

## CLI Commands

You can also bypass the UI:

| Command                                        | Description                                                         |
| ---------------------------------------------- | ------------------------------------------------------------------- |
| `try-rs`                                       | Opens the TUI                                                       |
| `try-rs <name>`                                | Create (or jump to) a named experiment                              |
| `try-rs <word> <word> ...`                     | Multi-word name, joined with `name_separator` (default: space; e.g. `aaa-bbb-ccc` with `name_separator = "-"`) |
| `try-rs <https://github.com/user/repo>`        | Clones a repository into the tries folder (shallow by default)      |
| `try-rs <https://github.com/user/repo> <name>` | Clones a repository into a specific folder name (destination)       |
| `try-rs <https://github.com/user/repo/pull/123>` | Clones the repository and checks out pull request #123             |
| `try-rs -f <url>` / `try-rs --full-clone`     | Full clone instead of the default shallow clone (`--depth 1 --shallow-submodules --no-single-branch`) |
| `try-rs -w <name>` / `try-rs --worktree`       | Create a git worktree from current repository (must be inside repo; creates the branch if missing, jumps if the worktree exists, uses the first tries dir) |
| `try-rs --setup <shell>`                       | Setup shell integration (fish, zsh, bash, nu-shell, power-shell)    |
| `try-rs --setup-stdout <shell>`                | Print shell integration script to stdout (for manual/home-manager setup) |
| `try-rs --setup-clear`                            | Remove shell integration for all installed shells                   |
| `try-rs --completions <shell>`                 | Generate shell completion script (manual setups only; `--setup` already embeds completions) |
| `try-rs --inline-picker [--inline-height <n>]` | Open the picker inline (non-fullscreen). `--inline-height` requires `--inline-picker` (clamped to min 8) |
| `try-rs --show-preview --show-legend`          | Explicitly show panel sections                                      |
| `try-rs --hide-preview --hide-disk`            | Explicitly hide panel sections                                      |
| `try-rs --show-right-panel` / `--hide-right-panel` | Explicitly show/hide the right panel                            |
| `try-rs --version`                             | Show application version                                            |
| `try-rs --help`                                | Show help message                                                   |

Note: each `--show-*` flag can be overridden by its `--hide-*` counterpart.

## Fork notes

This is a personal fork of [tassiovirginio/try-rs](https://github.com/tassiovirginio/try-rs):
see [CHANGELOG.md](CHANGELOG.md) for what diverges from upstream v1.7.17 and
[AGENTS.md](AGENTS.md) for build/install/branch conventions. Upstream remains the
source for releases of the original project.

## Inspiration

This project is a Rust port and re-imagination of the excellent [try](https://github.com/tobi/try) tool by **Tobi Lütke**.

While the original is a lightweight Ruby script, **try-rs** aims to bring the same philosophy, "Your experiments deserve a home", but with the performance, type safety, and modern TUI capabilities (using [Ratatui](https://github.com/ratatui/ratatui)) of the Rust ecosystem.

## Contributing

Pull requests are welcome! For major changes, please open an issue first to discuss what you would like to change.

📄 License
[MIT](LICENSE)
