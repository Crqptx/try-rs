use crate::cli::Shell;
use crate::config::{get_base_config_dir, get_config_dir};
use anyhow::Result;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const FISH_PICKER_FUNCTION: &str = r#"function try-rs-picker
    set -l picker_args --inline-picker

    if set -q TRY_RS_PICKER_HEIGHT
        if string match -qr '^[0-9]+$' -- "$TRY_RS_PICKER_HEIGHT"
            set picker_args $picker_args --inline-height $TRY_RS_PICKER_HEIGHT
        end
    end

    if status --is-interactive
        printf "\n"
    end

    set command (TRY_RS_SHELL=fish command try-rs $picker_args | string collect; test $pipestatus[1] -eq 0)
    set command_status $status
    if test $command_status -ne 0
        return $command_status
    end

    if test $command_status -eq 0; and test -n "$command"
        eval $command
    end

    if status --is-interactive
        printf "\033[A"
        # oh-my-posh caches the prompt; plain repaint keeps the old path after cd.
        if functions -q omp_repaint_prompt
            omp_repaint_prompt
        else
            commandline -f repaint
        end
    end
end
"#;

/// Detects the interactive shell the user is running so setup can offer the
/// correct integration script.
///
/// On Windows this matters because `try-rs` may run under PowerShell, git bash
/// (MINGW), or another shell. We previously hardcoded `PowerShell` for *every*
/// Windows process, which left git-bash/zsh/fish users without integration —
/// so `try-rs` ran as the raw binary and printed `cd` instead of evaluating it.
/// We now inspect `$SHELL` and only fall back to PowerShell when it is unset.
pub fn detect_shell_type() -> Option<Shell> {
    if std::env::var("NU_VERSION").is_ok() {
        return Some(Shell::NuShell);
    }

    let shell = std::env::var("SHELL").unwrap_or_default();
    if cfg!(windows) {
        return detect_shell_windows(&shell);
    }

    shell_from_path_str(&shell)
}

/// Classify a shell from a `$SHELL`-style value by exact file stem
/// (basename minus extension), never by substring: `C:\Users\Manuel\pwsh.exe`
/// must not become NuShell via "ma**nu**el", nor `fisher\bash.exe` become Fish.
fn shell_from_path_str(shell: &str) -> Option<Shell> {
    let base = shell.rsplit(['/', '\\']).next().unwrap_or("");
    let stem = match base.rfind('.') {
        Some(i) if i > 0 => &base[..i],
        _ => base,
    };
    match stem.to_ascii_lowercase().as_str() {
        "fish" => Some(Shell::Fish),
        "zsh" => Some(Shell::Zsh),
        "bash" => Some(Shell::Bash),
        "nu" | "nushell" => Some(Shell::NuShell),
        "pwsh" | "powershell" => Some(Shell::PowerShell),
        _ => None,
    }
}

/// Pure, testable core of [`detect_shell_type`] for the Windows branch.
/// Falls back to PowerShell when `$SHELL` is empty or unrecognised
/// (a real PowerShell session has no meaningful `$SHELL`).
pub fn detect_shell_windows(shell_env: &str) -> Option<Shell> {
    Some(shell_from_path_str(shell_env).unwrap_or(Shell::PowerShell))
}

/// Returns the shell integration script content for the given shell type.
/// This is used by --setup-stdout to print the content to stdout.
pub fn get_shell_content(shell: &Shell) -> String {
    let completions = get_completions_script(shell);
    match shell {
        Shell::Fish => {
            format!(
                r#"function try-rs
    # Output-only commands bypass capture; workspace options still navigate.
    for arg in $argv
        if string match -q -- '--help' $arg; or contains -- $arg -h --version -V --setup --setup-stdout --setup-clear --completions
            command try-rs $argv
            return
        end
    end

    # Captures the output of the binary (stdout) which is the "cd" command
    # The TUI is rendered on stderr, so it doesn't interfere.
    set command (TRY_RS_SHELL=fish command try-rs $argv | string collect; test $pipestatus[1] -eq 0)
    set command_status $status
    if test $command_status -ne 0
        return $command_status
    end

    if test $command_status -eq 0; and test -n "$command"
        eval $command
    end
end

{picker_function}

{completions}"#,
                picker_function = FISH_PICKER_FUNCTION,
            )
        }
        Shell::Zsh => {
            format!(
                r#"try-rs() {{
    # Output-only commands bypass capture; workspace options still navigate.
    for arg in "$@"; do
        case "$arg" in
            -h|--help|-V|--version|--setup|--setup-stdout|--setup-clear|--completions) command try-rs "$@"; return ;;
        esac
    done

    # Captures the output of the binary (stdout) which is the "cd" command
    # The TUI is rendered on stderr, so it doesn't interfere.
    local output
    output=$(TRY_RS_SHELL=bash command try-rs "$@") || return $?

    if [ -n "$output" ]; then
        eval "$output"
    fi
}}

{completions}"#
            )
        }
        Shell::Bash => {
            format!(
                r#"try-rs() {{
    # Output-only commands bypass capture; workspace options still navigate.
    for arg in "$@"; do
        case "$arg" in
            -h|--help|-V|--version|--setup|--setup-stdout|--setup-clear|--completions) command try-rs "$@"; return ;;
        esac
    done

    # Captures the output of the binary (stdout) which is the "cd" command
    # The TUI is rendered on stderr, so it doesn't interfere.
    local output
    output=$(TRY_RS_SHELL=bash command try-rs "$@") || return $?

    if [ -n "$output" ]; then
        eval "$output"
    fi
}}

{completions}"#
            )
        }
        Shell::PowerShell => {
            format!(
                r#"# try-rs integration for PowerShell
function try-rs {{
    $binaryName = if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {{ 'try-rs.exe' }} else {{ 'try-rs' }}
    $binary = (Get-Command $binaryName -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
    # Output-only commands bypass capture; workspace options still navigate.
    foreach ($a in $args) {{
        if ($a -in @('-h', '--help', '-V', '--version', '--setup', '--setup-stdout', '--setup-clear', '--completions')) {{
            & $binary @args
            return
        }}
    }}

    # Use file redirect to capture the output path from try-rs.exe.
    # The TUI is rendered on stderr, so it doesn't interfere.
    # On Windows, capturing stdout with $(try-rs.exe @args) can fail after the
    # TUI exits raw mode / alternate screen, causing the "cd" command to print
    # to the terminal instead of being evaluated. File redirect (>) is a
    # kernel-level handle redirect set up before the process starts, so it
    # is not affected by console mode changes.
    $tempFile = [System.IO.Path]::GetTempFileName()
    $previousShell = $env:TRY_RS_SHELL
    $previousEncoding = [Console]::OutputEncoding
    try {{
        $env:TRY_RS_SHELL = 'powershell'
        # Windows PowerShell 5.1 decodes native stdout using the console code page.
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
        & $binary @args > $tempFile
        $commandStatus = $LASTEXITCODE
        $command = Get-Content $tempFile -Raw
    }} finally {{
        [Console]::OutputEncoding = $previousEncoding
        $env:TRY_RS_SHELL = $previousShell
        Remove-Item $tempFile -ErrorAction SilentlyContinue
    }}
    if ($commandStatus -eq 0 -and $command) {{
        Invoke-Expression $command.Trim()
    }}
}}

{completions}"#
            )
        }
        Shell::NuShell => {
            format!(
                r#"def --env --wrapped try-rs [
    name_or_url?: string@__try_rs_complete
    ...args
] {{
    let all_args = (if $name_or_url == null {{ [] }} else {{ [$name_or_url] }} | append $args)

    # Output-only commands bypass capture; workspace options still navigate.
    if ($all_args | any {{ |arg| $arg in ['-h' '--help' '-V' '--version' '--setup' '--setup-stdout' '--setup-clear' '--completions'] }}) {{
        ^try-rs ...$all_args
        return
    }}

    # Capture output. Stderr (TUI) goes directly to terminal.
    let output = (with-env {{ TRY_RS_SHELL: "nu" }} {{ ^try-rs ...$all_args }} | str trim)

    if ($output | is-not-empty) {{
        if ($output | str starts-with "cd ") {{
            # The cd payload is a literal path; never evaluate it as code.
            let path = ($output | str replace --regex '^cd ' '')
            if ($path | path exists) {{
                cd $path
            }}
        }} else {{
            # If it's not a cd command, it's likely an editor command
            nu -c $output
        }}
    }}
}}

{completions}"#,
                completions = get_completions_script(shell),
            )
        }
    }
}

/// Returns the tab completion script for the given shell.
/// This provides dynamic completion of directory names from the tries_path.
pub fn get_completions_script(shell: &Shell) -> String {
    match shell {
        Shell::Fish => {
            r#"# try-rs tab completion for directory names
function __try_rs_get_tries_path
    # Check TRY_PATH environment variable first
    if set -q TRY_PATH
        # Check if contains comma
        if echo "$TRY_PATH" | command grep -q ","
            for path in (string split "," $TRY_PATH)
                printf '%s\n' (string trim $path)
            end
        else
            printf '%s\n' $TRY_PATH
        end
        return
    end
    
    # Try to read from config file
    set -l config_paths "$HOME/.config/try-rs/config.toml" "$HOME/.try-rs/config.toml"
    for config_path in $config_paths
        if test -f $config_path
            # Try tries_paths first, then tries_path (same order as try-rs itself).
            # Both support single or multiple paths separated by comma.
            for key in tries_paths tries_path
                set -l tries_path (command grep -E "^[[:space:]]*"{$key}"[[:space:]]*=" $config_path 2>/dev/null | command sed -E 's/.*=[[:space:]]*"?([^"]*)"?.*/\1/' | command sed "s|~|$HOME|g" | string trim)
                if test -n "$tries_path"
                    # Check if it contains comma (multiple paths)
                    if echo "$tries_path" | command grep -q ","
                        for path in (string split "," $tries_path)
                            printf '%s\n' (string trim $path)
                        end
                    else
                        printf '%s\n' $tries_path
                    end
                    return
                end
            end
        end
    end
    
    # Default path
    printf '%s\n' "$HOME/work/tries"
end

function __try_rs_complete_directories
    for tries_path in (__try_rs_get_tries_path)
        if test -d $tries_path
            command ls -1 $tries_path 2>/dev/null | while read -l dir
                if test -d "$tries_path/$dir"
                    echo $dir
                end
            end
        end
    end
end

complete -f -c try-rs -n '__fish_use_subcommand' -a '(__try_rs_complete_directories)' -d 'Try directory'
"#.to_string()
        }
        Shell::Zsh => {
            r#"# try-rs tab completion for directory names
_try_rs_get_tries_path() {
    # Check TRY_PATH environment variable first
    if [[ -n "${TRY_PATH}" ]]; then
        if [[ "${TRY_PATH}" == *","* ]]; then
            echo "${TRY_PATH}" | tr ',' '\n'
        else
            echo "${TRY_PATH}"
        fi
        return
    fi
    
    # Try to read from config file
    local config_paths=("$HOME/.config/try-rs/config.toml" "$HOME/.try-rs/config.toml")
    local config_path key tries_path
    for config_path in "${config_paths[@]}"; do
        if [[ -f "$config_path" ]]; then
            # Try tries_paths first, then tries_path (same order as try-rs itself).
            # Both support single or multiple paths separated by comma.
            for key in tries_paths tries_path; do
                tries_path=$(grep -E "^[[:space:]]*${key}[[:space:]]*=" "$config_path" 2>/dev/null | sed -E 's/.*=[[:space:]]*"?([^"]*)"?.*/\1/' | sed "s|~|$HOME|g" | sed -E 's/^[[:space:]]+//;s/[[:space:]]+$//')
                if [[ -n "$tries_path" ]]; then
                    if [[ "$tries_path" == *","* ]]; then
                        echo "$tries_path" | tr ',' '\n'
                    else
                        echo "$tries_path"
                    fi
                    return
                fi
            done
        fi
    done
    
    # Default path
    echo "$HOME/work/tries"
}

_try_rs_complete() {
    local -a dirs=()
    local tries_path

    while IFS= read -r tries_path; do
        if [[ -d "$tries_path" ]]; then
            local -a entries=("$tries_path"/*(N-/))
            dirs+=("${entries[@]:t}")
        fi
    done < <(_try_rs_get_tries_path)

    compadd -a dirs
}

compdef _try_rs_complete try-rs
"#.to_string()
        }
        Shell::Bash => {
            r#"# try-rs tab completion for directory names
_try_rs_get_tries_path() {
    # Check TRY_PATH environment variable first
    if [[ -n "${TRY_PATH}" ]]; then
        if [[ "${TRY_PATH}" == *","* ]]; then
            echo "${TRY_PATH}" | tr ',' '\n'
        else
            echo "${TRY_PATH}"
        fi
        return
    fi
    
    # Try to read from config file
    local config_paths=("$HOME/.config/try-rs/config.toml" "$HOME/.try-rs/config.toml")
    local config_path key tries_path
    for config_path in "${config_paths[@]}"; do
        if [[ -f "$config_path" ]]; then
            # Try tries_paths first, then tries_path (same order as try-rs itself).
            # Both support single or multiple paths separated by comma.
            for key in tries_paths tries_path; do
                tries_path=$(grep -E "^[[:space:]]*${key}[[:space:]]*=" "$config_path" 2>/dev/null | sed -E 's/.*=[[:space:]]*"?([^"]*)"?.*/\1/' | sed "s|~|$HOME|g" | sed -E 's/^[[:space:]]+//;s/[[:space:]]+$//')
                if [[ -n "$tries_path" ]]; then
                    if [[ "$tries_path" == *","* ]]; then
                        echo "$tries_path" | tr ',' '\n'
                    else
                        echo "$tries_path"
                    fi
                    return
                fi
            done
        fi
    done
    
    # Default path
    echo "$HOME/work/tries"
}

_try_rs_complete() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local dirs=""
    local tries_path dir

    # _try_rs_get_tries_path prints one path per line
    while IFS= read -r tries_path; do
        # Trim whitespace
        tries_path=$(echo "$tries_path" | xargs)

        if [[ -d "$tries_path" ]]; then
            # Get list of directories
            while IFS= read -r dir; do
                if [[ -d "$tries_path/$dir" ]]; then
                    dirs="$dirs $dir"
                fi
            done < <(ls -1 "$tries_path" 2>/dev/null)
        fi
    done < <(_try_rs_get_tries_path)
    
    COMPREPLY=($(compgen -W "$dirs" -- "$cur"))
}

complete -o default -F _try_rs_complete try-rs
"#.to_string()
        }
        Shell::PowerShell => {
            r#"# try-rs tab completion for directory names
Register-ArgumentCompleter -CommandName try-rs -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    
    # Get tries path from environment variable or default
    $triesPaths = $env:TRY_PATH
    if (-not $triesPaths) {
        # Try to read from config file
        $configPaths = @(
            "$env:USERPROFILE/.config/try-rs/config.toml",
            "$env:USERPROFILE/.try-rs/config.toml"
        )
        foreach ($configPath in $configPaths) {
            if (Test-Path $configPath) {
                $content = Get-Content $configPath -Raw
                # Try tries_paths first, then tries_path (same order as try-rs itself).
                # Both support single or multiple paths separated by comma.
                foreach ($key in @('tries_paths', 'tries_path')) {
                    if ($content -match ('(?m)^\s*' + $key + '\s*=\s*["'']?([^"''\r\n]+)["'']?')) {
                        $triesPaths = $matches[1].Replace('~', $env:USERPROFILE).Trim()
                        break
                    }
                }
                if ($triesPaths) { break }
            }
        }
    }
    
    # Default path
    if (-not $triesPaths) {
        $triesPaths = "$env:USERPROFILE/work/tries"
    }
    
    # Split by comma if multiple paths
    $pathArray = $triesPaths -split ','
    
    # Get directories from all paths
    foreach ($triesPath in $pathArray) {
        $triesPath = $triesPath.Trim()
        if (Test-Path $triesPath) {
            Get-ChildItem -Path $triesPath -Directory | 
                Where-Object { $_.Name -like "$wordToComplete*" } |
                ForEach-Object { 
                    [System.Management.Automation.CompletionResult]::new(
                        $_.Name, 
                        $_.Name, 
                        'ParameterValue', 
                        $_.Name
                    )
                }
        }
    }
}
"#.to_string()
        }
        Shell::NuShell => {
            r#"# try-rs tab completion for directory names
# Add this to your Nushell config or env file

export def __try_rs_get_tries_paths [] {
    # Check TRY_PATH environment variable first
    if ($env.TRY_PATH? | is-not-empty) {
        return ($env.TRY_PATH | split row "," | each { |s| $s | str trim })
    }
    
    # Try to read from config file
    let config_paths = [
        ($env.HOME | path join ".config" "try-rs" "config.toml"),
        ($env.HOME | path join ".try-rs" "config.toml")
    ]
    
    for config_path in $config_paths {
        if ($config_path | path exists) {
            let config = (open $config_path)
            # Try tries_paths first, then tries_path (same order as try-rs itself).
            # Both support single or multiple paths separated by comma.
            let path = ($config.tries_paths? | default ($config.tries_path? | default ""))
            if ($path | is-not-empty) {
                return ($path | split row "," | each { |s| ($s | str trim | str replace "~" $env.HOME) } | where { |s| $s | is-not-empty })
            }
        }
    }
    
    # Default path
    [($env.HOME | path join "work" "tries")]
}

export def __try_rs_complete [context: string] {
    let tries_paths = (__try_rs_get_tries_paths)
    
    mut all_dirs = []
    for tries_path in $tries_paths {
        if ($tries_path | path exists) {
            let dirs = (ls $tries_path | where type == "dir" | get name | path basename)
            $all_dirs = ($all_dirs | append $dirs)
        }
    }
    $all_dirs
}
"#.to_string()
        }
    }
}

/// Returns only the completion script (for --completions flag)
pub fn get_completion_script_only(shell: &Shell) -> String {
    let completions = get_completions_script(shell);
    match shell {
        Shell::NuShell => {
            // For NuShell, we need to provide a different format when used standalone
            r#"# try-rs tab completion for directory names
# Add this to your Nushell config

def __try_rs_get_tries_paths [] {
    if ($env.TRY_PATH? | is-not-empty) {
        return ($env.TRY_PATH | split row "," | each { |s| $s | str trim })
    }

    let config_paths = [
        ($env.HOME | path join ".config" "try-rs" "config.toml"),
        ($env.HOME | path join ".try-rs" "config.toml")
    ]

    for config_path in $config_paths {
        if ($config_path | path exists) {
            let config = (open $config_path)
            # Try tries_paths first, then tries_path (same order as try-rs itself)
            let path = ($config.tries_paths? | default ($config.tries_path? | default ""))
            if ($path | is-not-empty) {
                return ($path | split row "," | each { |s| ($s | str trim | str replace "~" $env.HOME) } | where { |s| $s | is-not-empty })
            }
        }
    }

    [($env.HOME | path join "work" "tries")]
}

def __try_rs_complete [context: string] {
    mut all_dirs = []
    for tries_path in (__try_rs_get_tries_paths) {
        if ($tries_path | path exists) {
            let dirs = (ls $tries_path | where type == "dir" | get name | path basename)
            $all_dirs = ($all_dirs | append $dirs)
        }
    }
    $all_dirs
}

# Register completion
export extern try-rs [
    name_or_url?: string@__try_rs_complete
    destination?: string
    ...words: string
    --setup: string
    --setup-stdout: string
    --completions: string
    --full-clone(-f)
    --worktree(-w): string
]
"#.to_string()
        }
        _ => completions,
    }
}

/// Get the expected file path for a shell's integration script.
///
/// Fish integration goes into the Fish functions directory; all other shells
/// use the try-rs config directory.
pub fn get_shell_integration_path(shell: &Shell) -> PathBuf {
    let config_dir = match shell {
        Shell::Fish => get_base_config_dir(),
        _ => get_config_dir(),
    };

    match shell {
        Shell::Fish => get_fish_functions_dir().join("try-rs.fish"),
        Shell::Zsh => config_dir.join("try-rs.zsh"),
        Shell::Bash => config_dir.join("try-rs.bash"),
        Shell::PowerShell => config_dir.join("try-rs.ps1"),
        Shell::NuShell => config_dir.join("try-rs.nu"),
    }
}

/// Get the Fish shell functions directory by querying `fish -c 'echo $__fish_config_dir'`.
///
/// Falls back to `$XDG_CONFIG_HOME/fish/functions` when fish cannot be invoked.
fn get_fish_functions_dir() -> PathBuf {
    if let Ok(output) = std::process::Command::new("fish")
        .args(["-c", "echo $__fish_config_dir"])
        .output()
        && output.status.success()
    {
        let output_str = String::from_utf8_lossy(&output.stdout);
        let path = PathBuf::from(output_str.trim()).join("functions");
        if path.exists() || path.parent().map(|p| p.exists()).unwrap_or(false) {
            return path;
        }
    }
    get_base_config_dir().join("fish").join("functions")
}

/// Write the Fish picker helper function (`try-rs-picker.fish`) to disk.
fn write_fish_picker_function() -> Result<PathBuf> {
    let file_path = get_fish_functions_dir().join("try-rs-picker.fish");
    if let Some(parent) = file_path.parent()
        && !parent.exists()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&file_path, FISH_PICKER_FUNCTION)?;
    eprintln!(
        "Fish picker function file created at: {}",
        file_path.display()
    );
    Ok(file_path)
}

/// Check whether shell integration has already been installed for the given shell.
pub fn is_shell_integration_configured(shell: &Shell) -> bool {
    // Fish's integration path resolution spawns `fish` to ask for its config
    // dir; the configured check runs on every interactive launch, so use the
    // standard candidate locations directly instead of spawning a process.
    if matches!(shell, Shell::Fish) {
        let in_base = get_base_config_dir().join("fish/functions/try-rs.fish");
        let in_home = dirs::home_dir()
            .map(|h| h.join(".config/fish/functions/try-rs.fish"))
            .unwrap_or_else(|| PathBuf::from(""));
        return in_base.exists() || in_home.exists();
    }
    get_shell_integration_path(shell).exists()
}

/// Append (or repair) the try-rs source line in an RC file.
///
/// Repairs stale lines: if our marker comment exists but the following source
/// line points somewhere else (e.g. a since-deleted temp dir from a test run),
/// the stale line is replaced in place instead of being left broken forever.
/// Creates the RC file when missing, so a created integration file never
/// suppresses the setup prompt for a shell that has no RC file yet.
fn append_source_to_rc(rc_path: &std::path::Path, source_cmd: &str) -> Result<()> {
    let create_eol = if rc_path.extension().is_some_and(|e| e == "ps1") {
        "\r\n"
    } else {
        "\n"
    };
    if rc_path.exists() {
        let content = fs::read_to_string(rc_path)?;
        if content.contains(source_cmd) {
            eprintln!("Configuration already present in {}", rc_path.display());
            return Ok(());
        }
        let eol = if content.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let had_trailing_newline = content.ends_with('\n');
        let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        if let Some(marker_idx) = lines
            .iter()
            .position(|l| l.contains("# try-rs integration"))
        {
            let next = marker_idx + 1;
            let stale_source = next < lines.len()
                && (lines[next].contains("try-rs")
                    || lines[next].trim_start().starts_with("source ")
                    || lines[next].trim_start().starts_with(". "));
            if stale_source {
                lines[next] = source_cmd.to_string();
                eprintln!("Repaired stale try-rs source line in {}", rc_path.display());
            } else {
                lines.insert(next, source_cmd.to_string());
                eprintln!("Added configuration to {}", rc_path.display());
            }
            let mut new_content = lines.join(eol);
            if had_trailing_newline {
                new_content.push_str(eol);
            }
            fs::write(rc_path, new_content)?;
        } else {
            let mut file = fs::OpenOptions::new().append(true).open(rc_path)?;
            write!(file, "{eol}# try-rs integration{eol}{source_cmd}{eol}")?;
            eprintln!("Added configuration to {}", rc_path.display());
        }
    } else {
        if let Some(parent) = rc_path.parent()
            && !parent.exists()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(
            rc_path,
            format!("# try-rs integration{create_eol}{source_cmd}{create_eol}"),
        )?;
        eprintln!("Created {} with try-rs integration", rc_path.display());
    }
    Ok(())
}

/// Write the shell integration script to disk and return its path.
/// Single-quote a path for a POSIX `source '...'` line (escape embedded quotes).
fn quoted_source_path(path: &std::path::Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

/// Single-quote a path for a PowerShell `. '...'` line (doubled-quote escape).
fn quoted_ps_path(path: &std::path::Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "''"))
}

fn write_shell_integration(shell: &Shell) -> Result<std::path::PathBuf> {
    let file_path = get_shell_integration_path(shell);
    if let Some(parent) = file_path.parent()
        && !parent.exists()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(&file_path, get_shell_content(shell))?;
    eprintln!(
        "{:?} function file created at: {}",
        shell,
        file_path.display()
    );
    Ok(file_path)
}

/// Sets up shell integration for the given shell.
pub fn setup_shell(shell: &Shell) -> Result<()> {
    let file_path = write_shell_integration(shell)?;
    let home_dir = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));

    match shell {
        Shell::Fish => {
            let _picker_path = write_fish_picker_function()?;
            let fish_config_path = home_dir.join(".config").join("fish").join("config.fish");
            eprintln!(
                "You may need to restart your shell or run 'source {}' to apply changes.",
                file_path.display()
            );
            eprintln!(
                "Optional: append the following to {} to bind Ctrl+T:",
                fish_config_path.display()
            );
            eprintln!("bind \\ct try-rs-picker");
            eprintln!("bind -M insert \\ct try-rs-picker");
        }
        Shell::Zsh => {
            let source_cmd = format!("source {}", quoted_source_path(&file_path));
            append_source_to_rc(&home_dir.join(".zshrc"), &source_cmd)?;
        }
        Shell::Bash => {
            let source_cmd = format!("source {}", quoted_source_path(&file_path));
            append_source_to_rc(&home_dir.join(".bashrc"), &source_cmd)?;
        }
        Shell::PowerShell => {
            let profile_path_ps7 = home_dir
                .join("Documents")
                .join("PowerShell")
                .join("Microsoft.PowerShell_profile.ps1");
            let profile_path_ps5 = home_dir
                .join("Documents")
                .join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1");
            let profile_path = if profile_path_ps7.exists() {
                profile_path_ps7
            } else if profile_path_ps5.exists() {
                profile_path_ps5
            } else {
                profile_path_ps7
            };

            if let Some(parent) = profile_path.parent()
                && !parent.exists()
            {
                fs::create_dir_all(parent)?;
            }

            let source_cmd = format!(". {}", quoted_ps_path(&file_path));
            if profile_path.exists() {
                append_source_to_rc(&profile_path, &source_cmd)?;
            } else {
                let mut file = fs::File::create(&profile_path)?;
                writeln!(file, "# try-rs integration")?;
                writeln!(file, "{}", source_cmd)?;
                eprintln!(
                    "PowerShell profile created and configured at: {}",
                    profile_path.display()
                );
            }

            eprintln!(
                "You may need to restart your shell or run '. {}' to apply changes.",
                profile_path.display()
            );
            eprintln!(
                "If you get an error about running scripts, you may need to run: Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned"
            );
        }
        Shell::NuShell => {
            let nu_config_path = dirs::config_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join("nushell")
                .join("config.nu");
            let source_cmd = format!("source {}", quoted_source_path(&file_path));
            if nu_config_path.exists() {
                append_source_to_rc(&nu_config_path, &source_cmd)?;
            } else {
                eprintln!("Could not find config.nu at {}", nu_config_path.display());
                eprintln!("Please add the following line manually:");
                eprintln!("{}", source_cmd);
            }
        }
    }

    Ok(())
}

/// Generates a standalone completion script for the given shell.
pub fn generate_completions(shell: &Shell) -> Result<()> {
    let script = get_completion_script_only(shell);
    print!("{}", script);
    Ok(())
}

/// Return a list of shells that are installed on the current system.
pub fn get_installed_shells() -> Vec<Shell> {
    let mut shells = Vec::new();
    for shell in [
        Shell::Fish,
        Shell::Zsh,
        Shell::Bash,
        Shell::PowerShell,
        Shell::NuShell,
    ] {
        if is_shell_installed(&shell) {
            shells.push(shell);
        }
    }
    shells
}

/// Check whether a supported shell is available on the system.
#[cfg(windows)]
fn is_shell_installed(shell: &Shell) -> bool {
    let shell_name = match shell {
        Shell::Fish => "fish",
        Shell::Zsh => "zsh",
        Shell::Bash => "bash",
        Shell::PowerShell => "pwsh",
        Shell::NuShell => "nu",
    };
    // `whereis` does not exist on Windows; `where` is the PATH lookup tool.
    std::process::Command::new("where")
        .arg(shell_name)
        .output()
        .map(|out| out.status.success() && !out.stdout.is_empty())
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_shell_installed(shell: &Shell) -> bool {
    let shell_name = match shell {
        Shell::Fish => "fish",
        Shell::Zsh => "zsh",
        Shell::Bash => "bash",
        Shell::PowerShell => "pwsh",
        Shell::NuShell => "nu",
    };

    let output = std::process::Command::new("whereis")
        .arg(shell_name)
        .output();

    match output {
        Ok(out) => {
            let result = String::from_utf8_lossy(&out.stdout);
            let trimmed = result.trim();
            !trimmed.is_empty()
                && !trimmed.ends_with(':')
                && trimmed.starts_with(&format!("{}: ", shell_name))
        }
        Err(_) => false,
    }
}

/// Remove shell integration for all installed shells, including RC-file cleanup.
pub fn clear_shell_setup() -> Result<()> {
    let installed_shells = get_installed_shells();
    // Clean up leftovers too: a shell that was uninstalled after setup still
    // leaves its integration file and RC lines behind.
    let candidates: Vec<Shell> = [
        Shell::Fish,
        Shell::Zsh,
        Shell::Bash,
        Shell::PowerShell,
        Shell::NuShell,
    ]
    .into_iter()
    .filter(|shell| installed_shells.contains(shell) || get_shell_integration_path(shell).exists())
    .collect();

    if candidates.is_empty() {
        eprintln!("No supported shells found on this system.");
        return Ok(());
    }

    eprintln!("Detected shells: {:?}\n", installed_shells);

    eprintln!("Files to be removed:");

    for shell in &candidates {
        let paths = get_shell_config_paths(shell);

        for path in &paths {
            eprintln!("  - {}", path.display());
        }

        if shell == &Shell::Fish {
            let fish_functions = get_fish_functions_dir();
            eprintln!(
                "  - {}",
                fish_functions.join("try-rs-picker.fish").display()
            );
        }
    }

    eprintln!("\nRemoving files...");

    for shell in &candidates {
        clear_shell_config(shell)?;
    }

    eprintln!("\nDone! Shell integration removed.");
    Ok(())
}

/// Remove integration files and RC-file entries for a single shell.
fn clear_shell_config(shell: &Shell) -> Result<()> {
    let integration_file = get_shell_integration_path(shell);
    if integration_file.exists() {
        fs::remove_file(&integration_file)?;
        eprintln!("Removed integration file: {}", integration_file.display());
    }

    if let Shell::Fish = shell {
        let picker_path = get_fish_functions_dir().join("try-rs-picker.fish");
        if picker_path.exists() {
            fs::remove_file(&picker_path)?;
            eprintln!("Removed picker file: {}", picker_path.display());
        }
    }

    // Clean up RC files instead of deleting them
    let home_dir = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    let rc_files = match shell {
        Shell::Zsh => vec![home_dir.join(".zshrc")],
        Shell::Bash => vec![home_dir.join(".bashrc")],
        Shell::NuShell => vec![
            dirs::config_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join("nushell")
                .join("config.nu"),
        ],
        Shell::PowerShell => {
            let profile_path_ps7 = home_dir
                .join("Documents")
                .join("PowerShell")
                .join("Microsoft.PowerShell_profile.ps1");
            let profile_path_ps5 = home_dir
                .join("Documents")
                .join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1");
            vec![profile_path_ps7, profile_path_ps5]
        }
        _ => vec![],
    };

    for rc_path in rc_files {
        if rc_path.exists() {
            remove_source_from_rc(&rc_path)?;
        }
    }

    Ok(())
}

/// Remove try-rs source lines from an RC file.
///
/// Only our marker line and the source line belonging to it (plus legacy
/// standalone `source ...try-rs...` / `. ...try-rs...` lines) are removed;
/// other lines merely mentioning try-rs are kept. The file's existing line
/// ending style and trailing newline are preserved.
fn remove_source_from_rc(rc_path: &std::path::Path) -> Result<()> {
    let content = fs::read_to_string(rc_path)?;
    if !content.contains("try-rs") {
        return Ok(());
    }
    let eol = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let had_trailing_newline = content.ends_with('\n');
    let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut kept: Vec<String> = Vec::with_capacity(lines.len());
    let mut changed = false;
    let mut iter = lines.into_iter().peekable();
    while let Some(line) = iter.next() {
        if line.contains("# try-rs integration") {
            changed = true;
            // Drop our source line too when it directly follows the marker.
            if let Some(next) = iter.peek() {
                let trimmed = next.trim_start();
                if next.contains("try-rs")
                    && (trimmed.starts_with("source ")
                        || trimmed.starts_with(". ")
                        || trimmed.starts_with("[ -f "))
                {
                    iter.next();
                }
            }
            continue;
        }
        let trimmed = line.trim_start();
        let is_legacy_source = line.contains("try-rs")
            && (trimmed.starts_with("source ") || trimmed.starts_with(". "));
        if is_legacy_source {
            changed = true;
            continue;
        }
        kept.push(line);
    }
    if changed {
        let mut new_content = kept.join(eol);
        if had_trailing_newline && !new_content.is_empty() {
            new_content.push_str(eol);
        }
        fs::write(rc_path, new_content)?;
        eprintln!("Cleaned up integration lines from {}", rc_path.display());
    }
    Ok(())
}

/// Get the config file paths associated with a given shell's integration.
fn get_shell_config_paths(shell: &Shell) -> Vec<PathBuf> {
    vec![get_shell_integration_path(shell)]
}
