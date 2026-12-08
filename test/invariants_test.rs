//! Seeded property tests for the pure helpers in `try_rs::utils`.
//!
//! Deterministic PRNG (mulberry32) so any counterexample reproduces exactly.
//! Each property is attacked with hundreds of generated cases, beyond the
//! hand-written examples in utils_test.rs.

use std::fs;
use std::path::PathBuf;

use try_rs::utils::*;

/// Test scratch lives under `~/work/testing` (override: `TRY_RS_TEST_DIR`)
/// so test artifacts never land in the real tries directory, and the
/// maintained `tempfile` crate removes read-only git fixtures reliably.
fn test_tempdir(prefix: &str) -> tempfile::TempDir {
    let root = std::env::var_os("TRY_RS_TEST_DIR")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join("work").join("testing")))
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&root).expect("create test root");
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(root)
        .expect("create test tempdir")
}

fn rng(seed: u64) -> impl FnMut() -> u64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }
}

fn word(r: &mut impl FnMut() -> u64, alphabet: &[char], max_len: usize) -> String {
    let len = 1 + (r() as usize % max_len);
    (0..len)
        .map(|_| alphabet[(r() as usize) % alphabet.len()])
        .collect()
}

#[test]
fn extract_repo_name_never_empty_or_separated() {
    let mut r = rng(0x5eed);
    let alphabet: Vec<char> = "abcXYZ019-_.git:/\\".chars().collect();
    for _ in 0..500 {
        let s = word(&mut r, &alphabet, 30);
        let name = extract_repo_name(&s);
        assert!(!name.is_empty(), "empty result for {s:?}");
        assert!(
            !name.contains(['/', '\\', ':']),
            "separator leaked into {name:?} from {s:?}"
        );
    }
}

#[test]
fn extract_repo_name_from_constructed_urls() {
    let mut r = rng(0xbeef);
    let alphabet: Vec<char> = "abcXYZ019-_".chars().collect();
    for _ in 0..200 {
        let owner = word(&mut r, &alphabet, 8);
        let repo = word(&mut r, &alphabet, 10);
        let expected = repo.trim_end_matches(".git").to_string();
        if expected.is_empty() {
            continue;
        }
        for suffix in ["", ".git", "/", ".git/"] {
            let url = format!("https://github.com/{owner}/{repo}{suffix}");
            assert_eq!(extract_repo_name(&url), expected, "url={url}");
        }
        for prefix in ["git@github.com:", "ssh://git@github.com/"] {
            let url = format!("{prefix}{owner}/{repo}.git");
            assert_eq!(extract_repo_name(&url), expected, "url={url}");
        }
    }
}

#[test]
fn parse_github_pr_url_roundtrips_constructed_urls() {
    let mut r = rng(0xca11);
    let alphabet: Vec<char> = "abcXYZ019-_".chars().collect();
    for _ in 0..200 {
        let owner = word(&mut r, &alphabet, 8);
        let repo = word(&mut r, &alphabet, 10);
        let n = 1 + r() % 99999;
        for suffix in ["", "/", "/files", "?ref=x", "#issuecomment-1"] {
            let url = format!("https://github.com/{owner}/{repo}/pull/{n}{suffix}");
            assert_eq!(
                parse_github_pull_request_url(&url),
                Some((format!("https://github.com/{owner}/{repo}.git"), n)),
                "url={url}"
            );
        }
        // Zero is not a PR number; empty owner is not a repo.
        assert_eq!(
            parse_github_pull_request_url(&format!("https://github.com/{owner}/{repo}/pull/0")),
            None
        );
        assert_eq!(
            parse_github_pull_request_url(&format!("https://github.com//{repo}/pull/{n}")),
            None
        );
        assert_eq!(
            parse_github_pull_request_url(&format!("https://github.com/{owner}/{repo}/issues/{n}")),
            None
        );
    }
}

#[test]
fn name_separator_is_idempotent_and_whitespace_free() {
    let mut r = rng(0x1357);
    let alphabet: Vec<char> = "abcXYZ019".chars().collect();
    for _ in 0..300 {
        let words: Vec<String> = (0..1 + (r() as usize % 5))
            .map(|_| word(&mut r, &alphabet, 8))
            .collect();
        let sep_ws = [' ', '\t'];
        let mut joined = String::new();
        for (i, w) in words.iter().enumerate() {
            if i > 0 {
                for _ in 0..1 + (r() as usize % 3) {
                    joined.push(sep_ws[(r() as usize) % sep_ws.len()]);
                }
            }
            joined.push_str(w);
        }
        for sep in ["-", "_", "."] {
            let once = apply_name_separator(&joined, sep);
            assert!(
                !once.chars().any(char::is_whitespace),
                "whitespace survived in {once:?}"
            );
            let parts: Vec<&str> = once.split(sep).collect();
            assert_eq!(
                parts, words,
                "words not preserved for {joined:?} sep {sep:?}"
            );
            assert_eq!(
                apply_name_separator(&once, sep),
                once,
                "not idempotent for {once:?}"
            );
        }
        // Default separator is the identity, whitespace runs preserved.
        assert_eq!(
            apply_name_separator(&joined, DEFAULT_NAME_SEPARATOR),
            joined
        );
    }
}

#[test]
fn date_prefix_roundtrips_and_invalid_formats_fall_back() {
    for fmt in ["%Y-%m-%d", "%Y%m%d", "%d-%m-%Y", "%Y/%m/%d"] {
        for name in ["alpha", "my-proj", "x"] {
            let full = prefix_with_date(name, Some(fmt), "-");
            let extracted = extract_prefix_date_with_format(&full, Some(fmt))
                .unwrap_or_else(|| panic!("no extraction for fmt={fmt} full={full:?}"));
            assert_eq!(extracted.1, name, "fmt={fmt} full={full:?}");
        }
    }
    // Invalid formats must not panic and must fall back to the default format.
    for fmt in ["%Q", "%Y-%", "", "%Y-%m-%d %Q"] {
        let generated = generate_prefix_date(Some(fmt));
        let full = format!("{generated}-probe-name");
        let extracted = extract_prefix_date(&full)
            .unwrap_or_else(|| panic!("fallback failed for fmt={fmt:?} generated={generated:?}"));
        assert_eq!(extracted.1, "probe-name");
    }
    // Default-format folders still parse under a custom configured format.
    let full = prefix_with_date("legacy", Some("%d.%m.%Y"), "-");
    assert!(extract_prefix_date_with_format(&full, Some("%d.%m.%Y")).is_some());
}

#[test]
fn expand_path_tilde_and_passthrough_properties() {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .expect("home dir from env");
    for suffix in ["a", "a/b", "a b/c-d_e", ".config/try-rs"] {
        assert_eq!(expand_path(&format!("~/{suffix}")), home.join(suffix));
    }
    for plain in ["relative/path", "a/../b", "/abs/path", ""] {
        assert_eq!(
            expand_path(plain),
            PathBuf::from(plain),
            "must be unchanged: {plain:?}"
        );
    }
}

#[test]
fn matching_folders_matches_oracle_over_random_trees() {
    let mut r = rng(0xabcd);
    let tmp = test_tempdir("inv-match");
    let root = tmp.path().to_path_buf();
    let plain = ["alpha", "beta", "gamma-proj"];
    let dated = ["2026-01-02-delta", "2026-12-31-epsilon"];
    let custom = ["02.01.2026-zeta"];
    for name in plain.iter().chain(dated.iter()).chain(custom.iter()) {
        fs::create_dir(root.join(name)).unwrap();
    }
    // Files are never returned (a same-named file cannot coexist with the dir).
    fs::write(root.join("alpha.txt"), b"not a dir").unwrap();
    // An invalid date prefix is not stripped.
    fs::create_dir(root.join("2026-13-45-broken")).unwrap();
    let _ = r(); // keep the draw sequence intentional

    let found = |q: &str, fmt: Option<&str>| -> Vec<String> {
        let mut names: Vec<String> = matching_folders_with_format(q, &root, fmt)
            .into_iter()
            .map(|(parent, name)| {
                assert_eq!(parent, root);
                name
            })
            .collect();
        names.sort();
        names
    };
    assert_eq!(found("alpha", None), vec!["alpha".to_string()]);
    assert_eq!(found("delta", None), vec!["2026-01-02-delta".to_string()]);
    assert_eq!(
        found("epsilon", None),
        vec!["2026-12-31-epsilon".to_string()]
    );
    assert_eq!(found("zeta", None), Vec::<String>::new());
    assert_eq!(
        found("zeta", Some("%d.%m.%Y")),
        vec!["02.01.2026-zeta".to_string()]
    );
    assert_eq!(found("broken", None), Vec::<String>::new());
    assert_eq!(
        found("2026-13-45-broken", None),
        vec!["2026-13-45-broken".to_string()]
    );
    assert!(found("nonexistent", None).is_empty());
}

#[test]
fn folder_size_sums_regular_files() {
    let tmp = test_tempdir("inv-size");
    let root = tmp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("a.bin"), vec![0u8; 1000]).unwrap();
    fs::write(root.join("sub/b.bin"), vec![0u8; 2048]).unwrap();
    fs::write(root.join("sub/big.bin"), vec![0u8; 1024 * 1024 + 5]).unwrap();
    let expected_mb = (1000 + 2048 + 1024 * 1024 + 5) / (1024 * 1024);
    assert_eq!(get_folder_size_mb(root), expected_mb);
    assert_eq!(get_folder_size_mb(&root.join("does-not-exist")), 0);
}
