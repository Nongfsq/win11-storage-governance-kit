"""Validate the storage governance skill pack.

Usage:
    python scripts/validate-pack.py [ROOT]      validate the pack at ROOT (default: cwd)
    python scripts/validate-pack.py --self-test check that the validator catches known defects
"""

from __future__ import annotations

import json
import re
import shutil
import sys
import tempfile
from pathlib import Path

SKILL_DIR = "skills/win11-storage-governance"
SKILL_MAX_LINES = 120

CORE_FILES = [
    "README.md",
    "README.zh-CN.md",
    "AGENTS.md",
    "VERSION",
    "LICENSE",
    "CHANGELOG.md",
    "skill-pack.json",
    f"{SKILL_DIR}/SKILL.md",
    f"{SKILL_DIR}/agents/openai.yaml",
    "scripts/install.ps1",
    "examples/dry-runs.md",
    "examples/usage-benchmark.md",
    "examples/replay-log-template.md",
]

FORBIDDEN_PATTERNS = {
    "user profile path": r"C:\\Users\\(?!<User>|Public\b)[A-Za-z0-9._-]+",
    "private project path": r"[A-Z]:\\Project\\[^\\\r\n]+",
    "package-specific AppData path": r"AppData\\Local\\Packages\\Microsoft\.DesktopAppInstaller_8wekyb3d8bbwe",
    "email address": r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
    "timestamped log name": r"20\d{6}-\d{6}",
    "Steam account ID": r"\b7656119\d{10}\b",
    "concrete app manifest": r"appmanifest_\d+\.acf",
}

# Drive letters other than C: must be role placeholders such as <ToolsDrive>:\.
# Case-sensitive; the lookbehind skips registry roots such as HKLM:\ and HKCU:\.
DRIVE_LETTER_PATTERNS = {
    "concrete drive letter": r"(?<![A-Za-z0-9<])[ABD-Z]:\\",
    "concrete drive letter (zh)": r"(?<![A-Za-z0-9<])[ABD-TV-Z] ?盘",  # U 盘 means a USB stick
}

SCAN_SUFFIXES = {".md", ".json", ".ps1", ".py", ".yaml", ".yml", ".txt"}
SELF = "scripts/validate-pack.py"


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="ignore")


def h2_count(text: str) -> int:
    in_fence = False
    count = 0
    for line in text.splitlines():
        if line.startswith("```"):
            in_fence = not in_fence
        elif not in_fence and line.startswith("## "):
            count += 1
    return count


def validate(root: Path) -> list[str]:
    errors: list[str] = []

    for rel in CORE_FILES:
        if not (root / rel).exists():
            errors.append(f"Missing required file: {rel}")

    version = read(root / "VERSION").strip() if (root / "VERSION").exists() else ""

    # Manifest: name, version, and every listed skill and doc exist.
    manifest_path = root / "skill-pack.json"
    if manifest_path.exists():
        try:
            manifest = json.loads(read(manifest_path))
        except Exception as exc:  # noqa: BLE001 - report any parse failure
            errors.append(f"skill-pack.json is invalid JSON: {exc}")
            manifest = {}
        if manifest:
            if manifest.get("name") != "win11-storage-governance-kit":
                errors.append("skill-pack.json has unexpected name")
            if manifest.get("version") != version:
                errors.append(f"skill-pack.json version {manifest.get('version')!r} != VERSION {version!r}")
            if not manifest.get("skills"):
                errors.append("skill-pack.json has no skills")
            for skill in manifest.get("skills", []):
                if not (root / skill.get("path", "") / "SKILL.md").exists():
                    errors.append(f"skill-pack.json skill path has no SKILL.md: {skill.get('path')}")
            for doc in manifest.get("docs", []):
                if not (root / doc).exists():
                    errors.append(f"skill-pack.json lists a missing doc: {doc}")

    # CHANGELOG top entry matches VERSION.
    changelog = root / "CHANGELOG.md"
    if changelog.exists():
        match = re.search(r"^## (\S+)", read(changelog), flags=re.MULTILINE)
        if not match or match.group(1) != version:
            errors.append(f"CHANGELOG.md top entry {match.group(1) if match else None!r} != VERSION {version!r}")

    # SKILL.md: name, size, references it names exist, and no orphan references.
    skill_path = root / SKILL_DIR / "SKILL.md"
    if skill_path.exists():
        text = read(skill_path)
        if "name: win11-storage-governance" not in text:
            errors.append("SKILL.md missing expected skill name")
        if "[TODO" in text:
            errors.append("SKILL.md still contains TODO placeholders")
        if len(text.splitlines()) > SKILL_MAX_LINES:
            errors.append(f"SKILL.md is longer than {SKILL_MAX_LINES} lines; move detail into references")
        named = set(re.findall(r"references/([A-Za-z0-9._-]+\.md)", text))
        if not named:
            errors.append("SKILL.md names no references")
        for name in sorted(named):
            if not (root / SKILL_DIR / "references" / name).exists():
                errors.append(f"SKILL.md names a missing reference: references/{name}")
        ref_dir = root / SKILL_DIR / "references"
        if ref_dir.exists():
            for ref in sorted(ref_dir.glob("*.md")):
                if ref.name not in named:
                    errors.append(f"Reference not routed from SKILL.md: references/{ref.name}")
            for sub in ref_dir.iterdir():
                if sub.is_dir():
                    errors.append(f"References must be one level deep: {sub.relative_to(root).as_posix()}")

    # Bilingual READMEs keep the same section structure and link to each other.
    en, zh = root / "README.md", root / "README.zh-CN.md"
    if en.exists() and zh.exists():
        en_text, zh_text = read(en), read(zh)
        if h2_count(en_text) != h2_count(zh_text):
            errors.append(f"README section count differs: en={h2_count(en_text)} zh={h2_count(zh_text)}")
        if "README.zh-CN.md" not in en_text:
            errors.append("README.md does not link README.zh-CN.md")
        if "README.md" not in zh_text:
            errors.append("README.zh-CN.md does not link README.md")

    # Privacy scan.
    for path in sorted(root.rglob("*")):
        if not path.is_file() or ".git" in path.parts or path.suffix.lower() not in SCAN_SUFFIXES:
            continue
        rel = path.relative_to(root).as_posix()
        if rel == SELF:
            continue
        text = read(path)
        for label, pattern in FORBIDDEN_PATTERNS.items():
            if re.search(pattern, text, flags=re.IGNORECASE):
                errors.append(f"Potential private detail ({label}) in {rel}")
        for label, pattern in DRIVE_LETTER_PATTERNS.items():
            found = re.search(pattern, text)
            if found:
                line = text.count("\n", 0, found.start()) + 1
                errors.append(f"{label.capitalize()} in {rel}:{line}; use a role placeholder such as <ToolsDrive>")

    return errors


def self_test() -> int:
    """Copy this pack to a temp dir, confirm it passes, then confirm each defect is caught."""
    source = Path(__file__).resolve().parents[1]

    def mutate_append(rel: str, text: str):
        def apply(root: Path) -> None:
            p = root / rel
            p.write_text(read(p) + text, encoding="utf-8")
        return apply

    def mutate_write(rel: str, text: str):
        return lambda root: (root / rel).write_text(text, encoding="utf-8")

    def mutate_delete(rel: str):
        return lambda root: (root / rel).unlink()

    def mutate_replace(rel: str, old: str, new: str):
        def apply(root: Path) -> None:
            p = root / rel
            p.write_text(read(p).replace(old, new, 1), encoding="utf-8")
        return apply

    ref_dir = f"{SKILL_DIR}/references"
    cases = [
        ("drive letter", mutate_append("examples/dry-runs.md", "\nMove it to E:\\Games\n"), "Concrete drive letter"),
        ("drive letter zh", mutate_append("README.zh-CN.md", "\n放到 W 盘\n"), "Concrete drive letter (zh)"),
        ("email", mutate_append("docs/compatibility.md", "\nperson@example.org\n"), "email address"),
        ("steam id", mutate_append("docs/compatibility.md", "\n76561190000000000\n"), "Steam account ID"),
        ("missing reference", mutate_delete(f"{ref_dir}/game-libraries.md"), "missing reference"),
        ("orphan reference", mutate_write(f"{ref_dir}/extra-notes.md", "# Extra\n"), "not routed"),
        ("version drift", mutate_replace("VERSION", read(source / "VERSION").strip(), "9.9.9"), "VERSION"),
        ("readme drift", mutate_append("README.md", "\n## Extra Section\n"), "README section count"),
        ("missing core file", mutate_delete("examples/usage-benchmark.md"), "Missing required file"),
    ]

    failures = 0
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp) / "base"
        shutil.copytree(source, base, ignore=shutil.ignore_patterns(".git", "__pycache__"))
        baseline = validate(base)
        if baseline:
            print("SELF-TEST FAIL: clean copy does not validate:")
            for error in baseline:
                print(f"  {error}")
            return 1
        print("ok   clean copy validates")
        for index, (name, apply, expected) in enumerate(cases):
            case_root = Path(tmp) / f"case{index}"
            shutil.copytree(base, case_root)
            apply(case_root)
            errors = validate(case_root)
            if any(expected in error for error in errors):
                print(f"ok   catches {name}")
            else:
                failures += 1
                print(f"FAIL does not catch {name}; got: {errors}")
    print("SELF-TEST OK" if not failures else f"SELF-TEST FAIL: {failures} case(s)")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return self_test()
    root = Path(argv[1]).resolve() if len(argv) > 1 else Path.cwd()
    errors = validate(root)
    if errors:
        for error in errors:
            print(f"ERROR: {error}")
        return 1
    print(f"OK: validated {root}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
