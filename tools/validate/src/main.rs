//! Maintainer check for the storage governance skill kit.
//!
//! Usage (from the repository root):
//!     cargo run --manifest-path tools/validate/Cargo.toml -- .
//!     cargo test --manifest-path tools/validate/Cargo.toml
//!
//! Standard library only. Users of the skill never need this tool.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const SKILL_DIR: &str = "skills/win11-storage-governance";
const SKILL_MAX_LINES: usize = 120;
const DESCRIPTION_MAX: usize = 1024;
const REPO_URL: &str = "https://github.com/Nongfsq/win11-storage-governance-kit";

/// Root README plus its translations, in switcher order.
const READMES: &[&str] = &[
    "README.md",
    "i18n/README.zh-CN.md",
    "i18n/README.zh-TW.md",
    "i18n/README.ja.md",
    "i18n/README.ko.md",
    "i18n/README.es.md",
];

const CORE_FILES: &[&str] = &[
    "AGENTS.md",
    "VERSION",
    "LICENSE",
    "CHANGELOG.md",
    "examples/dry-runs.md",
    "examples/usage-benchmark.md",
    "examples/replay-log-template.md",
];

const SCAN_EXTENSIONS: &[&str] = &["md", "json", "yaml", "yml", "toml", "txt", "rs"];
/// Skipped by the privacy scan: build output and this tool's own sources (they hold test samples).
const SCAN_SKIP: &[&str] = &[".git", "target", "tools/validate/src"];

fn main() -> ExitCode {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let errors = validate(&root);
    if errors.is_empty() {
        println!("OK: validated {}", root.display());
        ExitCode::SUCCESS
    } else {
        for error in &errors {
            println!("ERROR: {error}");
        }
        ExitCode::FAILURE
    }
}

fn read(path: &Path) -> Option<String> {
    fs::read(path)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

pub fn validate(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();

    for rel in CORE_FILES.iter().chain(READMES) {
        if !root.join(rel).is_file() {
            errors.push(format!("Missing required file: {rel}"));
        }
    }

    check_version(root, &mut errors);
    check_skill(root, &mut errors);
    check_readmes(root, &mut errors);
    check_skill_language(root, &root.join(SKILL_DIR), &mut errors);
    scan_privacy(root, root, &mut errors);
    errors
}

/// The skill itself is English only; translations belong in `i18n/`.
fn check_skill_language(root: &Path, dir: &Path, errors: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            check_skill_language(root, &path, errors);
            continue;
        }
        let Some(text) = read(&path) else { continue };
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        for (number, line) in text.lines().enumerate() {
            if has_cjk(line) {
                errors.push(format!(
                    "Non-English (CJK) text in the skill (keep skills English-only) in {rel}:{}",
                    number + 1
                ));
            }
        }
    }
}

/// Chinese, Japanese, or Korean characters, including full-width punctuation.
fn has_cjk(line: &str) -> bool {
    line.chars().any(|c| {
        matches!(c as u32,
            0x3000..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7AF | 0xFF00..=0xFFEF)
    })
}

fn check_version(root: &Path, errors: &mut Vec<String>) {
    let version = read(&root.join("VERSION"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let changelog = read(&root.join("CHANGELOG.md")).unwrap_or_default();
    let top = changelog
        .lines()
        .find_map(|line| line.strip_prefix("## "))
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or("");
    if version.is_empty() || top != version {
        errors.push(format!(
            "CHANGELOG.md top entry '{top}' does not match VERSION '{version}'"
        ));
    }
}

fn check_skill(root: &Path, errors: &mut Vec<String>) {
    let skill_dir = root.join(SKILL_DIR);
    let Some(text) = read(&skill_dir.join("SKILL.md")) else {
        errors.push(format!("Missing required file: {SKILL_DIR}/SKILL.md"));
        return;
    };

    // Frontmatter: the portable Agent Skill format every host reads.
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        errors.push("SKILL.md must start with '---' frontmatter".into());
    }
    let front: Vec<&str> = lines.by_ref().take_while(|line| *line != "---").collect();
    let field = |key: &str| {
        front
            .iter()
            .find_map(|line| line.strip_prefix(key))
            .map(str::trim)
    };
    match field("name:") {
        Some("win11-storage-governance") => {}
        other => errors.push(format!(
            "SKILL.md name is {other:?}, expected \"win11-storage-governance\""
        )),
    }
    match field("description:") {
        None | Some("") => errors.push("SKILL.md has no description".into()),
        Some(desc) => {
            if desc.chars().count() > DESCRIPTION_MAX {
                errors.push(format!(
                    "SKILL.md description is longer than {DESCRIPTION_MAX} characters"
                ));
            }
            if desc.contains('<') || desc.contains('>') {
                errors.push("SKILL.md description must not contain angle brackets".into());
            }
        }
    }
    if text.contains("[TODO") {
        errors.push("SKILL.md still contains TODO placeholders".into());
    }
    if text.lines().count() > SKILL_MAX_LINES {
        errors.push(format!(
            "SKILL.md is longer than {SKILL_MAX_LINES} lines; move detail into references"
        ));
    }

    // Every reference SKILL.md names exists, and every reference file is named.
    let named = referenced_files(&text);
    if named.is_empty() {
        errors.push("SKILL.md names no references".into());
    }
    let ref_dir = skill_dir.join("references");
    for name in &named {
        if !ref_dir.join(name).is_file() {
            errors.push(format!(
                "SKILL.md names a missing reference: references/{name}"
            ));
        }
    }
    if let Ok(entries) = fs::read_dir(&ref_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() {
                errors.push(format!(
                    "References must be one level deep: references/{name}"
                ));
            } else if name.ends_with(".md") && !named.contains(&name) {
                errors.push(format!(
                    "Reference not routed from SKILL.md: references/{name}"
                ));
            }
        }
    }
}

/// File names that appear as `references/<name>.md` in the text.
fn referenced_files(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (index, _) in text.match_indices("references/") {
        let rest = &text[index + "references/".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            .collect();
        if name.ends_with(".md") {
            found.insert(name);
        }
    }
    found
}

fn check_readmes(root: &Path, errors: &mut Vec<String>) {
    let texts: Vec<(&str, String)> = READMES
        .iter()
        .filter_map(|rel| read(&root.join(rel)).map(|text| (*rel, text)))
        .collect();
    let Some((_, source)) = texts.first() else {
        return;
    };
    let source_sections = h2_count(source);
    let source_fences = fence_count(source);

    for (rel, text) in &texts {
        if h2_count(text) != source_sections {
            errors.push(format!(
                "{rel} has {} sections; README.md has {source_sections}",
                h2_count(text)
            ));
        }
        if fence_count(text) != source_fences {
            errors.push(format!(
                "{rel} has {} code blocks; README.md has {source_fences}",
                fence_count(text)
            ));
        }
        if !text.contains(REPO_URL) {
            errors.push(format!("{rel} does not contain the repository link"));
        }
        // Language switcher: every other README is linked by its path relative to this one.
        for other in READMES.iter().filter(|other| **other != *rel) {
            let link = relative_link(rel, other);
            if !text.contains(&format!("({link})")) {
                errors.push(format!(
                    "{rel} does not link {link} in its language switcher"
                ));
            }
        }
    }
}

fn relative_link(from: &str, to: &str) -> String {
    match (from.starts_with("i18n/"), to.strip_prefix("i18n/")) {
        (true, Some(sibling)) => sibling.to_string(),
        (true, None) => format!("../{to}"),
        (false, _) => to.to_string(),
    }
}

fn h2_count(text: &str) -> usize {
    let mut in_fence = false;
    text.lines()
        .filter(|line| {
            if line.starts_with("```") {
                in_fence = !in_fence;
                return false;
            }
            !in_fence && line.starts_with("## ")
        })
        .count()
}

fn fence_count(text: &str) -> usize {
    text.lines().filter(|line| line.starts_with("```")).count() / 2
}

fn scan_privacy(root: &Path, dir: &Path, errors: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if SCAN_SKIP
            .iter()
            .any(|skip| rel == *skip || rel.starts_with(&format!("{skip}/")))
        {
            continue;
        }
        if path.is_dir() {
            scan_privacy(root, &path, errors);
            continue;
        }
        let scanned = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| SCAN_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()));
        if !scanned {
            continue;
        }
        let Some(text) = read(&path) else { continue };
        for (number, line) in text.lines().enumerate() {
            for finding in privacy_findings(line) {
                errors.push(format!("{finding} in {rel}:{}", number + 1));
            }
        }
    }
}

/// Labels of private-looking details found in one line.
pub fn privacy_findings(line: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if has_concrete_drive_letter(line) {
        found.push("Concrete drive letter (use a role placeholder such as <ToolsDrive>)");
    }
    if has_concrete_drive_letter_zh(line) {
        found.push("Concrete drive letter in Chinese text (use a role name)");
    }
    if has_user_profile_path(line) {
        found.push("Real user profile path (use C:\\Users\\<User>)");
    }
    if line.contains(":\\Project\\") {
        found.push("Private project path");
    }
    if has_email(line) {
        found.push("Email address");
    }
    if has_digit_run(line, 17, Some("7656119")) {
        found.push("Steam account ID");
    }
    if has_concrete_app_manifest(line) {
        found.push("Concrete Steam app manifest name");
    }
    if has_timestamp_name(line) {
        found.push("Timestamped log or file name");
    }
    found
}

/// A letter other than C followed by `:\`, not part of a word (so HKLM:\ passes) and not a placeholder.
fn has_concrete_drive_letter(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    chars.windows(3).enumerate().any(|(i, w)| {
        w[0].is_ascii_uppercase()
            && w[0] != 'C'
            && w[1] == ':'
            && w[2] == '\\'
            && (i == 0 || !(chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '<'))
    })
}

/// "E 盘" / "E盘" style. C 盘 is the system drive; U 盘 means a USB stick.
fn has_concrete_drive_letter_zh(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    (0..chars.len()).any(|i| {
        let letter = chars[i];
        if !letter.is_ascii_uppercase() || letter == 'C' || letter == 'U' {
            return false;
        }
        if i > 0 && (chars[i - 1].is_ascii_alphanumeric() || chars[i - 1] == '<') {
            return false;
        }
        matches!(
            (chars.get(i + 1), chars.get(i + 2)),
            (Some('盘'), _) | (Some(' '), Some('盘'))
        )
    })
}

fn has_user_profile_path(line: &str) -> bool {
    line.match_indices("C:\\Users\\").any(|(index, needle)| {
        let rest = &line[index + needle.len()..];
        !(rest.is_empty()
            || rest.starts_with("<User>")
            || rest.starts_with("Public")
            || rest.starts_with('<'))
    })
}

fn has_email(line: &str) -> bool {
    let is_local = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    line.match_indices('@').any(|(index, _)| {
        let local_ok = line[..index].chars().next_back().is_some_and(is_local);
        let domain: String = line[index + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
            .collect();
        let domain = domain.trim_end_matches('.');
        let tld_ok = domain.rsplit_once('.').is_some_and(|(host, tld)| {
            !host.is_empty() && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
        });
        local_ok && tld_ok
    })
}

/// A run of exactly `len` digits, optionally starting with `prefix`.
fn has_digit_run(line: &str, len: usize, prefix: Option<&str>) -> bool {
    line.split(|c: char| !c.is_ascii_digit())
        .any(|run| run.len() == len && prefix.is_none_or(|p| run.starts_with(p)))
}

fn has_concrete_app_manifest(line: &str) -> bool {
    line.match_indices("appmanifest_").any(|(index, needle)| {
        let rest = &line[index + needle.len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        !digits.is_empty() && rest[digits.len()..].starts_with(".acf")
    })
}

/// `20yymmdd-hhmmss`, as left by tools that stamp log or backup names.
fn has_timestamp_name(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.windows(15).enumerate().any(|(i, w)| {
        let digits = |range: std::ops::Range<usize>| w[range].iter().all(u8::is_ascii_digit);
        w.starts_with(b"20")
            && digits(2..8)
            && w[8] == b'-'
            && digits(9..15)
            && (i == 0 || !bytes[i - 1].is_ascii_digit())
            && bytes.get(i + 15).is_none_or(|b| !b.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap()
    }

    fn copy_tree(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap().flatten() {
            let name = entry.file_name();
            if name == ".git" || name == "target" {
                continue;
            }
            let (src, dst) = (entry.path(), to.join(&name));
            if src.is_dir() {
                copy_tree(&src, &dst);
            } else {
                fs::copy(&src, &dst).unwrap();
            }
        }
    }

    /// A fresh copy of this repository in a unique temp directory.
    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kit-validate-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        copy_tree(&repo_root(), &dir);
        dir
    }

    fn append(root: &Path, rel: &str, extra: &str) {
        let path = root.join(rel);
        let text = read(&path).unwrap();
        fs::write(path, text + extra).unwrap();
    }

    fn assert_caught(name: &str, mutate: impl FnOnce(&Path), expected: &str) {
        let root = fixture(name);
        mutate(&root);
        let errors = validate(&root);
        let _ = fs::remove_dir_all(&root);
        assert!(
            errors.iter().any(|e| e.contains(expected)),
            "{name}: expected '{expected}', got {errors:?}"
        );
    }

    #[test]
    fn repository_validates() {
        let errors = validate(&repo_root());
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn detectors() {
        assert!(has_concrete_drive_letter(r"copy to E:\Games"));
        assert!(!has_concrete_drive_letter(
            r"C:\Windows and <ToolsDrive>:\Tools"
        ));
        assert!(!has_concrete_drive_letter(
            r"HKLM:\SOFTWARE and HKCU:\Software"
        ));
        assert!(has_concrete_drive_letter_zh("放到 W 盘"));
        assert!(has_concrete_drive_letter_zh("放到W盘"));
        assert!(!has_concrete_drive_letter_zh("C 盘和 U 盘"));
        assert!(has_user_profile_path(r"C:\Users\someone\AppData"));
        assert!(!has_user_profile_path(
            r"C:\Users\<User>\AppData and C:\Users\Public"
        ));
        assert!(has_email("write to person@example.org"));
        assert!(!has_email("uses: actions/checkout@v4"));
        assert!(has_digit_run("id 76561190000000000", 17, Some("7656119")));
        assert!(!has_digit_run("id 7656119000", 17, Some("7656119")));
        assert!(has_concrete_app_manifest("appmanifest_12345.acf"));
        assert!(!has_concrete_app_manifest("appmanifest_<appid>.acf"));
        assert!(has_timestamp_name("copy-20260101-120000.log"));
        assert!(!has_timestamp_name("date 2026-12-15"));
        assert!(has_cjk("Use for C盘清理"));
        assert!(has_cjk("ディスク"));
        assert!(has_cjk("디스크"));
        assert!(!has_cjk("Plain English, café, naïve – dash"));
    }

    #[test]
    fn catches_non_english_skill_text() {
        assert_caught(
            "language",
            |r| {
                append(
                    r,
                    &format!("{SKILL_DIR}/references/runbook.md"),
                    "\n分区合并\n",
                )
            },
            "Non-English (CJK) text in the skill",
        );
    }

    #[test]
    fn catches_drive_letter() {
        assert_caught(
            "drive",
            |r| append(r, "examples/dry-runs.md", "\nMove it to E:\\Games\n"),
            "Concrete drive letter",
        );
    }

    #[test]
    fn catches_email() {
        assert_caught(
            "email",
            |r| append(r, "examples/dry-runs.md", "\nperson@example.org\n"),
            "Email address",
        );
    }

    #[test]
    fn catches_missing_reference() {
        assert_caught(
            "missing-ref",
            |r| fs::remove_file(r.join(SKILL_DIR).join("references/game-libraries.md")).unwrap(),
            "missing reference",
        );
    }

    #[test]
    fn catches_orphan_reference() {
        assert_caught(
            "orphan-ref",
            |r| {
                fs::write(
                    r.join(SKILL_DIR).join("references/extra-notes.md"),
                    "# Extra\n",
                )
                .unwrap()
            },
            "not routed",
        );
    }

    #[test]
    fn catches_version_drift() {
        assert_caught(
            "version",
            |r| fs::write(r.join("VERSION"), "9.9.9\n").unwrap(),
            "does not match VERSION",
        );
    }

    #[test]
    fn catches_readme_drift() {
        assert_caught(
            "readme",
            |r| append(r, "i18n/README.ja.md", "\n## Extra\n"),
            "sections",
        );
    }

    #[test]
    fn catches_broken_language_switcher() {
        assert_caught(
            "switcher",
            |r| {
                let path = r.join("i18n/README.es.md");
                let text = read(&path)
                    .unwrap()
                    .replace("(README.ko.md)", "(README.kr.md)");
                fs::write(path, text).unwrap();
            },
            "language switcher",
        );
    }

    #[test]
    fn catches_bad_frontmatter() {
        assert_caught(
            "frontmatter",
            |r| {
                let path = r.join(SKILL_DIR).join("SKILL.md");
                let text = read(&path)
                    .unwrap()
                    .replacen("description: ", "description: <bad> ", 1);
                fs::write(path, text).unwrap();
            },
            "angle brackets",
        );
    }
}
