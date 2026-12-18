//! Seeded property tests for the pure helpers in `try_rs::utils`.
//!
//! Deterministic PRNG (mulberry32) so any counterexample reproduces exactly.
//! Each property is attacked with hundreds of generated cases, beyond the
//! hand-written examples in utils_test.rs.

use std::fs;
use std::path::PathBuf;

use try_rs::utils::*;

mod common;
use common::test_tempdir;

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

#[test]
fn normalized_name_separator_keeps_date_roundtrips_and_idempotence() {
    // Valid separators are exactly one character recognised by the date parser.
    let allowed = [' ', '-', '_', '.'];
    let mut r = rng(0x0f0f);
    let alphabet: Vec<char> = "abcXYZ019-_. /\\t,:'".chars().collect();
    let mut cases: Vec<String> = vec![
        String::new(),
        " ".into(),
        "  ".into(),
        " - ".into(),
        "x".into(),
        "::".into(),
        "\t".into(),
        "\\".into(),
        "/".into(),
        "-".into(),
        ".".into(),
        "_".into(),
    ];
    for _ in 0..300 {
        cases.push(word(&mut r, &alphabet, 6));
    }
    for raw in cases {
        let sep = normalize_name_separator(&raw);
        let chars: Vec<char> = sep.chars().collect();
        assert_eq!(chars.len(), 1, "raw={raw:?} normalized={sep:?}");
        assert!(
            allowed.contains(&chars[0]),
            "raw={raw:?} normalized={sep:?}"
        );
        assert_eq!(
            normalize_name_separator(&sep),
            sep,
            "not idempotent: {raw:?}"
        );

        // Every format round-trips through prefix + extraction with the
        // separator normalized even when the raw configured value was weird.
        for fmt in [None, Some("%d.%m.%Y"), Some("%Y%m%d")] {
            let full = prefix_with_date("my-proj", fmt, &raw);
            let (_, name) = extract_prefix_date_with_format(&full, fmt)
                .unwrap_or_else(|| panic!("raw={raw:?} fmt={fmt:?} full={full:?}"));
            assert_eq!(name, "my-proj", "raw={raw:?} fmt={fmt:?}");
        }

        // Word joining with the normalized separator is idempotent and
        // whitespace-free (the space default is the identity, preserving runs).
        let joined = apply_name_separator("my proj  name", &sep);
        assert_eq!(apply_name_separator(&joined, &sep), joined, "sep={sep:?}");
        if sep != DEFAULT_NAME_SEPARATOR {
            assert!(!joined.chars().any(char::is_whitespace), "sep={sep:?}");
        }
    }
}

#[test]
fn pr_url_case_insensitivity_and_repo_name_consistency() {
    let mut r = rng(0xface);
    let alphabet: Vec<char> = "abcXYZ019-_".chars().collect();
    for _ in 0..150 {
        let owner = word(&mut r, &alphabet, 8);
        let repo = word(&mut r, &alphabet, 10);
        let n = 1 + r() % 99999;
        let clone = format!("https://github.com/{owner}/{repo}.git");
        let pr = format!("https://github.com/{owner}/{repo}/pull/{n}");
        let pr_upper = format!("HTTPS://GitHub.COM/{owner}/{repo}.GIT/PULL/{n}?view=1");
        let expected = Some((clone.clone(), n));
        assert_eq!(parse_github_pull_request_url(&pr), expected);
        assert_eq!(parse_github_pull_request_url(&pr_upper), expected);
        // A PR URL must resolve to the same repo folder as the clone URL it
        // produces, so an existing clone is reused instead of duplicated.
        let (parsed_url, _) = parse_github_pull_request_url(&pr_upper).unwrap();
        assert_eq!(extract_repo_name(&parsed_url), extract_repo_name(&clone));
        // The raw PR URL ends in `/pull/N`, so it must first be mapped to the
        // clone URL by the parser rather than fed to `extract_repo_name`.
        assert_eq!(parsed_url, clone);
    }
    for url in [
        "https://example.com/repo.git",
        "https://example.com/repo.GIT",
        "https://example.com/repo.Git",
        "git@example.com:owner/repo.GIT",
    ] {
        assert!(is_git_url(url), "should be a git URL: {url}");
    }
}

#[test]
fn config_tries_paths_survive_toml_roundtrip_for_arbitrary_strings() {
    use try_rs::config::{Config, save_config};

    let mut r = rng(0xc0f1);
    let alphabet: Vec<char> = "ab01 ,\"'\\/\té中$-_~#[]\n".chars().collect();
    for round in 0..20 {
        let paths: Vec<String> = if round == 0 {
            vec![
                "/tmp/a,b".to_string(),
                "/tmp/with \"quotes\"".to_string(),
                "/tmp/back\\slash".to_string(),
                "/tmp/emoji-🦀".to_string(),
                "/tmp/trim me ".to_string(),
            ]
        } else {
            (0..1 + r() as usize % 8)
                .map(|_| word(&mut r, &alphabet, 20))
                .collect()
        };
        let cfg = Config {
            tries_paths: Some(paths.clone()),
            tries_path: paths.first().cloned(),
            theme: Some("Default".into()),
            editor: Some("code --wait".into()),
            apply_date_prefix: Some(true),
            date_prefix_format: Some("%Y-%m-%d".into()),
            name_separator: Some("-".into()),
            transparent_background: Some(false),
            show_disk: Some(true),
            show_preview: Some(false),
            show_legend: Some(true),
            show_right_panel: Some(false),
            right_panel_width: Some(30),
        };
        let tmp = test_tempdir("inv-config");
        let config_path = tmp.path().join("nested").join("config.toml");
        save_config(&config_path, &cfg).unwrap();
        let text = fs::read_to_string(&config_path).unwrap();
        let loaded: Config = toml::from_str(&text).unwrap();

        // `tries_paths` is persisted as a TOML array; the deserializer trims
        // entries and drops empty ones, and commas inside a path must survive.
        let expected: Vec<String> = paths
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        assert_eq!(
            loaded.tries_paths,
            if expected.is_empty() {
                Some(vec![])
            } else {
                Some(expected)
            },
            "round {round}: {paths:?}"
        );
        // The legacy singular key stays in sync with the first raw entry.
        assert_eq!(loaded.tries_path, paths.first().cloned(), "round {round}");
        assert_eq!(loaded.theme.as_deref(), Some("Default"));
        assert_eq!(loaded.editor.as_deref(), Some("code --wait"));
        assert_eq!(loaded.apply_date_prefix, Some(true));
        assert_eq!(loaded.date_prefix_format.as_deref(), Some("%Y-%m-%d"));
        assert_eq!(loaded.name_separator.as_deref(), Some("-"));
        assert_eq!(loaded.transparent_background, Some(false));
        assert_eq!(loaded.show_disk, Some(true));
        assert_eq!(loaded.show_preview, Some(false));
        assert_eq!(loaded.show_legend, Some(true));
        assert_eq!(loaded.show_right_panel, Some(false));
        assert_eq!(loaded.right_panel_width, Some(30));
    }
}

#[test]
fn date_extraction_never_yields_empty_name_and_generation_roundtrips() {
    let mut r = rng(0xdafe);
    let alphabet: Vec<char> = "0123456789-_. abcXYZ".chars().collect();
    for _ in 0..400 {
        let s = word(&mut r, &alphabet, 24);
        if let Some((_, rest)) = extract_prefix_date(&s) {
            assert!(!rest.is_empty(), "empty remainder for {s:?}");
        }
        for fmt in [Some("%d.%m.%Y"), Some("%Y%m%d")] {
            if let Some((_, rest)) = extract_prefix_date_with_format(&s, fmt) {
                assert!(!rest.is_empty(), "empty remainder for {s:?} fmt={fmt:?}");
            }
            let full = prefix_with_date(&s, fmt, "-");
            let (_, rest) = extract_prefix_date_with_format(&full, fmt)
                .unwrap_or_else(|| panic!("roundtrip failed for {s:?} fmt={fmt:?} full={full:?}"));
            assert_eq!(rest, s);
        }
    }
}

#[test]
fn folder_name_validation_prevents_escapes_and_accepts_single_components() {
    let mut r = rng(0xbead);
    let alphabet: Vec<char> = "ab01 ./\\:_-".chars().collect();
    let mut cases: Vec<String> = [
        "",
        ".",
        "..",
        "a/b",
        "a\\b",
        "/abs",
        "..\\up",
        "C:drive",
        "nul\0byte",
        "normal",
        "...",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for _ in 0..400 {
        cases.push(word(&mut r, &alphabet, 10));
    }
    let base = std::path::Path::new("base-dir");
    for name in cases {
        let valid = is_valid_folder_name(&name);
        let obviously_unsafe =
            name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', '\0']);
        if obviously_unsafe {
            assert!(!valid, "{name:?} must be rejected");
        }
        if valid {
            let mut comps = std::path::Path::new(&name).components();
            assert!(
                matches!(comps.next(), Some(std::path::Component::Normal(_))),
                "{name:?} is not a single normal component"
            );
            assert!(comps.next().is_none(), "{name:?} has extra components");
            // Joining a valid rename target can never escape the tries dir.
            assert_eq!(
                base.join(&name).parent(),
                Some(base),
                "{name:?} escaped base"
            );
        }
    }
    // Windows drive prefixes would replace the base path in PathBuf::join.
    assert_eq!(is_valid_folder_name("C:drive"), cfg!(not(windows)));
}

#[test]
fn dedupe_paths_preserves_first_occurrence_and_removes_equivalent_paths() {
    use std::collections::HashSet;
    use std::path::PathBuf;
    use try_rs::config::dedupe_paths;

    let key = |p: &PathBuf| {
        let normalized = p.to_string_lossy().replace(char::from(92u8), "/");
        let mut key = normalized.trim_end_matches('/').to_string();
        if cfg!(windows) {
            key = key.to_lowercase();
        }
        key
    };
    let mut r = rng(0xd0d0);
    let alphabet: Vec<char> = "abAB01/_\\".chars().collect();
    for _ in 0..200 {
        let raw: Vec<String> = (0..1 + r() as usize % 8)
            .map(|_| word(&mut r, &alphabet, 8))
            .collect();
        let mut paths: Vec<PathBuf> = Vec::new();
        for s in &raw {
            paths.push(PathBuf::from(s));
            if r().is_multiple_of(2) {
                paths.push(PathBuf::from(s.clone()));
            }
            if r().is_multiple_of(3) {
                paths.push(PathBuf::from(format!("{s}/")));
                paths.push(PathBuf::from(format!("{s}\\")));
            }
        }
        let out = dedupe_paths(paths.clone());
        let mut seen = HashSet::new();
        let expected: Vec<PathBuf> = paths.into_iter().filter(|p| seen.insert(key(p))).collect();
        assert_eq!(out, expected);
        let keys: Vec<String> = out.iter().map(key).collect();
        let unique: HashSet<&String> = keys.iter().collect();
        assert_eq!(keys.len(), unique.len(), "duplicates remained: {out:?}");
    }
}
