use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use chrono::{Local, NaiveDate, NaiveDateTime};

const DATE_PREFIX_FORMAT: &str = "%Y-%m-%d";

/// Default separator placed between the date prefix and the name, and between
/// the words of a multi-word name.
pub const DEFAULT_NAME_SEPARATOR: &str = " ";

/// Characters accepted between a date prefix and the rest of a folder name.
const DATE_PREFIX_SEPARATORS: &[char] = &[' ', '-', '_', '.'];

/// Checks if current directory is inside a git repository
pub fn is_inside_git_repo<P: AsRef<Path>>(path: P) -> bool {
    Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(path.as_ref())
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Check whether a git worktree at the given path is locked.
///
/// A worktree is considered locked when its `.git` file (not directory)
/// points to a parent repository that contains a `locked` file alongside
/// the worktree's administrative data.
pub fn is_git_worktree_locked(path: &Path) -> bool {
    let dot_git = path.join(".git");
    if dot_git.is_file() {
        let parent = parse_dot_git(&dot_git);
        match parent {
            Ok(parent_path) => {
                return parent_path.join("locked").exists();
            }
            Err(_) => {
                return false;
            }
        }
    }
    false
}

/// Checks if a path is a git worktree (not the main working tree)
/// A worktree has a .git file (not directory) that points to the main repo
pub fn is_git_worktree(path: &Path) -> bool {
    let dot_git = path.join(".git");
    // A .git file only marks a worktree when it parses to an existing gitdir;
    // a stray/bogus .git file is a plain folder (and fs::rename can move it).
    dot_git.is_file()
        && parse_dot_git(&dot_git)
            .map(|target| target.exists())
            .unwrap_or(false)
}

/// Parse a `.git` file (worktree pointer) and return the path it points to.
fn parse_dot_git(dot_git: &Path) -> std::io::Result<PathBuf> {
    let target = PathBuf::from(first_line(&std::fs::read(dot_git)?));
    if target.is_absolute() {
        Ok(target)
    } else {
        // Git writes absolute paths, but resolve relative ones against the
        // worktree (the .git file's directory), not the process CWD.
        Ok(dot_git
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(target))
    }
}

/// Extract the first path component from a `.git` worktree pointer file.
///
/// The file format is `gitdir: /path/to/worktree\n`. This function skips
/// the `gitdir: ` prefix and returns everything up to the first newline.
#[cfg(unix)]
pub fn first_line(bytes: &[u8]) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(
        bytes
            .iter()
            .copied()
            .skip_while(|&b| b != b' ')
            .skip(1)
            .take_while(|&b| b != b'\n' && b != b'\r')
            .collect::<Vec<_>>(),
    )
}

#[cfg(not(unix))]
pub fn first_line(bytes: &[u8]) -> OsString {
    let vec: Vec<u8> = bytes
        .iter()
        .copied()
        .skip_while(|&b| b != b' ')
        .skip(1)
        .take_while(|&b| b != b'\n' && b != b'\r')
        .collect();
    OsString::from(String::from_utf8_lossy(&vec).to_string())
}

/// Build a Git command without keeping the worktree directory open.
/// Windows cannot move or remove a directory used as a process working directory.
fn worktree_command(path: &Path) -> std::io::Result<Command> {
    let source = path.canonicalize()?;
    let dot_git = source.join(".git");
    let git_dir = if dot_git.is_file() {
        let administrative_path = parse_dot_git(&dot_git)?;
        if administrative_path.is_absolute() {
            administrative_path
        } else {
            source.join(administrative_path)
        }
    } else {
        dot_git
    };
    let mut command = Command::new("git");
    command
        .arg("--git-dir")
        .arg(git_dir)
        .current_dir(source.parent().unwrap_or(&source));
    Ok(command)
}

/// Remove a Git worktree without locking its directory on Windows.
pub fn remove_git_worktree(path_to_remove: &Path) -> std::io::Result<std::process::Output> {
    let source = path_to_remove.canonicalize()?;
    // Dirty and locked worktrees need escalating force (git suggests
    // `remove -f -f` for locked+dirty); try plain first so the common
    // case never forces anything.
    let mut last = None;
    let attempts: &[&[&str]] = &[&[], &["--force"], &["--force", "--force"]];
    for force in attempts {
        let output = worktree_command(&source)?
            .arg("worktree")
            .arg("remove")
            .args(force.iter().copied())
            .arg(&source)
            .output()?;
        if output.status.success() {
            return Ok(output);
        }
        last = Some(output);
    }
    match last {
        Some(output) => Ok(output),
        None => Err(std::io::Error::other("worktree remove made no attempt")),
    }
}

/// Expand a path string, resolving a leading `~/` to the user's home directory.
pub fn expand_path(path_str: &str) -> PathBuf {
    if (path_str.starts_with("~/") || (cfg!(windows) && path_str.starts_with("~\\")))
        && let Some(home) = dirs::home_dir()
    {
        return home.join(&path_str[2..]);
    }
    PathBuf::from(path_str)
}

/// Check whether a string looks like a git URL.
///
/// Returns `true` if the string starts with `http://`, `https://`, `git@`,
/// `ssh://`, or ends with `.git`.
pub fn is_git_url(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("git@")
        || lower.starts_with("ssh://")
        || lower.ends_with(".git")
}

/// Extract the repository name from a git URL.
///
/// Strips the `.git` suffix and trailing slashes, then takes the last
/// path/colon-delimited component. Falls back to `"cloned-repo"` if
/// the URL is empty or has no identifiable name.
pub fn extract_repo_name(url: &str) -> String {
    let no_query = url.split(['?', '#']).next().unwrap_or(url);
    let trimmed = no_query.trim_end_matches('/');
    let without_git =
        if trimmed.len() >= 4 && trimmed[trimmed.len() - 4..].eq_ignore_ascii_case(".git") {
            &trimmed[..trimmed.len() - 4]
        } else {
            trimmed
        };
    if let Some(last_part) = without_git
        .rsplit(|c: char| c == '/' || c == char::from(92u8) || c == ':')
        .next()
        && !last_part.is_empty()
    {
        return last_part.to_string();
    }
    "cloned-repo".to_string()
}

/// Parse a GitHub pull request URL into the repository clone URL and PR number.
///
/// Accepts URLs such as `https://github.com/owner/repo/pull/123` (including
/// trailing path segments, query strings, and an optional `.git` suffix).
pub fn parse_github_pull_request_url(url: &str) -> Option<(String, u64)> {
    let lower = url.to_ascii_lowercase();
    let prefix_len = [
        "https://github.com/",
        "http://github.com/",
        "https://www.github.com/",
        "http://www.github.com/",
    ]
    .iter()
    .find(|p| lower.starts_with(**p))
    .map(|p| p.len())?;
    let rest = &url[prefix_len..];
    let path = rest.split(['?', '#']).next()?;
    let mut parts = path.trim_end_matches('/').split('/');
    let owner = parts.next()?;
    let repo = parts.next()?;
    let repo = if repo.len() >= 4 && repo[repo.len() - 4..].eq_ignore_ascii_case(".git") {
        &repo[..repo.len() - 4]
    } else {
        repo
    };
    if !parts.next()?.eq_ignore_ascii_case("pull") {
        return None;
    }
    let number = parts.next()?.parse::<u64>().ok()?;
    if number == 0 || owner.is_empty() || repo.is_empty() {
        return None;
    }
    Some((format!("https://github.com/{owner}/{repo}.git"), number))
}

/// Get the free disk space on the filesystem containing `path`, in megabytes.
///
/// Uses `statvfs` on Unix. Returns `None` when the path is invalid or when
/// querying the filesystem statistics fails. Always returns `None` on
/// non-Unix platforms (the default stub).
#[cfg(unix)]
pub fn get_free_disk_space_mb(path: &Path) -> Option<u64> {
    use std::ffi::CString;
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt;

    let c_path = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut stat: MaybeUninit<libc::statvfs> = MaybeUninit::uninit();

    unsafe {
        if libc::statvfs(c_path.as_ptr(), stat.as_mut_ptr()) == 0 {
            let stat = stat.assume_init();
            let free_bytes = (stat.f_bavail as u64) * (stat.f_frsize as u64);
            return Some(free_bytes / (1024 * 1024));
        }
    }
    None
}

#[cfg(windows)]
pub fn get_free_disk_space_mb(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available_to_caller: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut available: u64 = 0;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    if ok != 0 {
        Some(available / (1024 * 1024))
    } else {
        None
    }
}

#[cfg(not(any(unix, windows)))]
pub fn get_free_disk_space_mb(_path: &Path) -> Option<u64> {
    None
}

/// Parse a date prefix using `fmt` and return the parsed date plus the name.
fn extract_prefix_date_with_fmt(name: &str, fmt: &str) -> Option<(SystemTime, String)> {
    let (naive_date, rest) = NaiveDate::parse_and_remainder(name, fmt).ok()?;
    let rhs = rest.strip_prefix(DATE_PREFIX_SEPARATORS)?;
    if rhs.is_empty() {
        return None;
    }
    let dt: NaiveDateTime = naive_date.into();
    let dt_local = dt.and_local_timezone(Local).single()?;
    Some((dt_local.into(), rhs.into()))
}

/// Extract a `YYYY-MM-DD` date prefix from a directory name.
///
/// Returns the parsed `SystemTime` and the remainder of the name when the
/// name starts with a valid date followed by a separator (space, `-`, `_` or
/// `.`) and a non-empty name. Returns `None` otherwise.
pub fn extract_prefix_date(name: &str) -> Option<(SystemTime, String)> {
    extract_prefix_date_with_fmt(name, DATE_PREFIX_FORMAT)
}

/// Extract a date prefix honouring the configured `date_prefix_format`.
///
/// The configured format is tried first, then the default `%Y-%m-%d`, so
/// folders created before the format was changed are still recognised.
/// A format that does not describe a parseable date (for example `%Y`) simply
/// fails to parse and falls back to the default format.
pub fn extract_prefix_date_with_format(
    name: &str,
    format: Option<&str>,
) -> Option<(SystemTime, String)> {
    if let Some(fmt) = format
        && fmt != DATE_PREFIX_FORMAT
        && let Some(result) = extract_prefix_date_with_fmt(name, fmt)
    {
        return Some(result);
    }
    extract_prefix_date(name)
}

/// Generate a date string suitable as a directory name prefix.
///
/// Uses `%Y-%m-%d` by default. An optional custom format string can be
/// provided via the `format` parameter. An invalid format (for example `%Q`)
/// falls back to the default instead of panicking: `chrono`'s `DelayedFormat`
/// returns `fmt::Error` while being displayed, which `to_string()` would
/// otherwise turn into a panic.
pub fn generate_prefix_date(format: Option<&str>) -> String {
    let now = Local::now();
    let fmt = format.unwrap_or(DATE_PREFIX_FORMAT);
    let mut out = String::new();
    // A format can write successfully yet produce text that is not a complete
    // date (e.g. "%Y" or "%s"): folders created with it would never be
    // recognised as dated again. Only keep formats that round-trip.
    if write!(out, "{}", now.format(fmt)).is_ok()
        && !out.is_empty()
        && extract_prefix_date_with_fmt(&format!("{out}-probe"), fmt)
            .is_some_and(|(_, rest)| rest == "probe")
    {
        return out;
    }
    now.format(DATE_PREFIX_FORMAT).to_string()
}

/// Join the words of a folder name with the configured separator.
///
/// With the default separator (a space) the name is returned unchanged.
/// With any other separator, each run of whitespace is replaced by it, so
/// `"aaa bbb  ccc"` becomes `"aaa-bbb-ccc"` with `"-"`.
pub fn apply_name_separator(name: &str, separator: &str) -> String {
    if separator == DEFAULT_NAME_SEPARATOR {
        return name.to_string();
    }
    name.split_whitespace().collect::<Vec<_>>().join(separator)
}

/// Normalize a configured `name_separator` to a single character that the
/// date-prefix parser recognises (` `, `-`, `_` or `.`).
///
/// The separator is placed between the date prefix and the name, and
/// [`extract_prefix_date_with_format`] strips exactly one character from
/// [`DATE_PREFIX_SEPARATORS`]. Any other value (empty, multi-character,
/// whitespace-containing or a path separator) breaks date-prefix round-trips
/// or word splitting, so it falls back to `"-"`.
pub fn normalize_name_separator(separator: &str) -> String {
    let mut chars = separator.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if DATE_PREFIX_SEPARATORS.contains(&c) => separator.to_string(),
        _ => "-".to_string(),
    }
}

/// Prepend today's date prefix to `name`, joined by `separator`.
///
/// The separator is normalized with [`normalize_name_separator`] so the
/// resulting folder always parses as a dated name again.
pub fn prefix_with_date(name: &str, format: Option<&str>, separator: &str) -> String {
    let separator = normalize_name_separator(separator);
    format!("{}{}{}", generate_prefix_date(format), separator, name)
}

/// Whether `name` is a safe single-component folder name (rename target).
///
/// Rejects separators, dot segments, empty names and NUL. On Windows it also
/// rejects drive prefixes such as `C:name`, because `PathBuf::join` would
/// replace the tries directory with them instead of nesting inside it.
pub fn is_valid_folder_name(name: &str) -> bool {
    if name.is_empty() || name.contains(['/', '\\', '\0']) || name == "." || name == ".." {
        return false;
    }
    let mut components = Path::new(name).components();
    matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none()
}

/// Calculate the total size of a directory tree in megabytes.
///
/// Walks all nested directories and sums the sizes of regular files.
/// Symlinks (both file and directory) are intentionally skipped.
#[allow(dead_code)] // public API exercised by tests; the TUI uses the cancellable walk
pub fn get_folder_size_mb(path: &Path) -> u64 {
    get_folder_size_mb_cancellable(path, &AtomicBool::new(false))
}

/// Same walk, but honours a cancellation token checked per directory, so a
/// superseded background calculation stops promptly instead of walking the
/// whole tree to nobody. Returns 0 when cancelled.
pub fn get_folder_size_mb_cancellable(path: &Path, cancel: &AtomicBool) -> u64 {
    fn dir_size(path: &Path, cancel: &AtomicBool) -> u64 {
        let mut stack = vec![path.to_path_buf()];
        let mut size = 0u64;
        while let Some(dir) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                return 0;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.is_dir() {
                    stack.push(entry.path());
                } else if meta.is_file() {
                    size += meta.len();
                }
            }
        }
        size
    }
    dir_size(path, cancel) / (1024 * 1024)
}

/// Find folders inside `path` whose name (possibly date-prefixed) matches `name`.
///
/// Returns a list of `(parent_path, folder_name)` tuples for every immediate
/// subdirectory whose filename equals `name` or whose date-stripped display
/// name equals `name`. Recognises the default `%Y-%m-%d` date prefix.
///
/// This convenience wrapper is part of the library API used by the test suite.
/// The binary crate re-declares `mod utils` and calls
/// [`matching_folders_with_format`] instead, hence the `dead_code` allowance.
#[allow(dead_code)]
pub fn matching_folders(name: &str, path: &PathBuf) -> Vec<(PathBuf, String)> {
    matching_folders_with_format(name, path, None)
}

/// Like [`matching_folders`], but strips date prefixes using the configured
/// `date_prefix_format`, so folders created with a custom format can be found.
pub fn matching_folders_with_format(
    name: &str,
    path: &PathBuf,
    date_prefix_format: Option<&str>,
) -> Vec<(PathBuf, String)> {
    let mut result = vec![];
    if let Ok(read_dir) = fs::read_dir(path) {
        for entry in read_dir.flatten() {
            // DirEntry::metadata does not traverse the final link, so a
            // symlink/junction to a directory reports is_dir=false; follow
            // the link explicitly for those (immediate children only, so
            // junction loops cannot recurse here).
            let is_dir = entry.metadata().map(|m| m.is_dir()).unwrap_or(false)
                || (entry.file_type().map(|t| t.is_symlink()).unwrap_or(false)
                    && entry.path().is_dir());
            if is_dir {
                let filename = entry.file_name().to_string_lossy().to_string();
                if filename == name {
                    result.push((path.clone(), filename));
                } else if let Some((_, stripped_name)) =
                    extract_prefix_date_with_format(&filename, date_prefix_format)
                    && name == stripped_name
                {
                    result.push((path.clone(), filename));
                }
            }
        }
    }
    result.sort();
    result
}

/// The outcome of the folder selection process.
pub enum SelectionResult {
    /// A explicit folder that is guaranteed to exist already
    Folder(String),
    /// No existing match, a new folder should be created
    New(String),
    /// Nothing was selected in the UI, quit
    None,
}

/// Move a workspace while keeping Git worktree administration consistent.
pub fn move_workspace(source: &Path, destination: &Path) -> std::io::Result<()> {
    if is_git_worktree(source) {
        let source = source.canonicalize()?;
        let destination = if destination.is_absolute() {
            destination.to_path_buf()
        } else {
            std::env::current_dir()?.join(destination)
        };
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let output = worktree_command(&source)?
            .args(["worktree", "move"])
            .arg(&source)
            .arg(&destination)
            .output()?;
        if !output.status.success() {
            return Err(std::io::Error::other(
                String::from_utf8_lossy(&output.stderr).into_owned(),
            ));
        }
        Ok(())
    } else {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        match fs::rename(source, destination) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {
                copy_dir_all(source, destination)?;
                fs::remove_dir_all(source)
            }
            Err(e) => Err(e),
        }
    }
}

/// Recursive copy used only for cross-volume moves (fs::rename cannot span
/// volumes). Symlinks to files copy their target's content; symlinks to
/// directories are skipped so junction loops cannot recurse forever.
fn copy_dir_all(source: &Path, destination: &Path) -> std::io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let dest = destination.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            let target = fs::read_link(entry.path())?;
            let resolved = if target.is_absolute() {
                target
            } else {
                entry
                    .path()
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(target)
            };
            if resolved.is_file() {
                fs::copy(&resolved, &dest)?;
            }
        } else if file_type.is_dir() {
            copy_dir_all(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}
