# Changelog

## 0.3.1 - 2026-12-15

- The skill is English-only: replaced the two Chinese trigger keywords in the SKILL.md description with English ones. Translations stay in `i18n/`.
- The validator now rejects Chinese, Japanese, or Korean text anywhere under `skills/`.

## 0.3.0 - 2026-12-15

- Agent-neutral: removed `agents/openai.yaml` and Codex-specific wording; the kit is a portable Agent Skill that any agent can install or read from the repository link.
- No scripts for users: removed `scripts/install.ps1`. The README's prompt asks the agent to install the skill itself.
- References describe checks in words and keep only single-line built-in commands as examples; multi-line PowerShell templates are gone.
- Minimal multilingual READMEs: English in `README.md`, plus Simplified Chinese, Traditional Chinese, Japanese, Korean, and Spanish in `i18n/`, each with a language switcher and a copy-paste prompt.
- Replaced the Python validator with a std-only Rust tool in `tools/validate` (`cargo test`, `cargo run -- .`); it also checks SKILL.md frontmatter, so the Python `quick_validate.py` step is no longer needed.
- Project engineering: removed `skill-pack.json` (version now lives only in `VERSION` and `CHANGELOG.md`); merged agent compatibility notes into `docs/compatibility.md`; removed `docs/brand-metadata.md`; added `docs/README.md` as the docs index; marked references as the source of truth over the long guides; documented tag-based releases.

## 0.2.0 - 2026-12-15

- Widened scope from C-drive cleanup to whole-machine storage governance: the C drive stays the entry point, and plans now cover where moved data lands.
- Added references: `adaptive-planning.md` (whole-machine survey, layout patterns by hardware, research and learning loop), `drive-roles-and-moves.md` (worth-it check, Dev Drive scope, partition merge feasibility, migration cost), `verified-migration.md` (copy, hash-verify, then delete; guarded dry-run-first scripts; registry backup; hard links; WOF compression; Windows pitfalls), `game-libraries.md` (launcher moves, shared installs, account ownership, post-move sweep), `cache-and-env-hygiene.md` (overriding variables, stale junctions, PATH rules), and `agent-conduct.md`.
- Added the Chinese guide `docs/windows-11-multi-drive-governance.md`.
- SKILL.md now routes every reference through one table and adds gates for worth-it checks, verified moves, and partition changes.
- Replaced concrete drive letters with role placeholders (`<ToolsDrive>`, `<DevDrive>`, `<DataDrive>`, `<GamesDrive>`, ...) across docs and templates; dev caches now map to the Dev Drive role and tools stay on NTFS.
- Extended the device profile template with physical disks, partition order, and launchers; added dry runs and benchmark criteria for whole-machine scenarios.
- Rebuilt `scripts/validate-pack.py`: derives required references from SKILL.md, checks version agreement and README parity, rejects concrete drive letters and account IDs, and adds `--self-test`.
- Added `docs/agents/project-profile.md` and updated `AGENTS.md`; validation is documented as local because GitHub Actions is disabled for the repository.

## 0.1.0 - 2026-05-29

- Initial standalone project.
- Added long-form Windows 11 C-drive governance guide.
- Added `win11-storage-governance` skill with privacy and safety gates.
- Added install and validation scripts.
- Prepared project for open-source release with English and Chinese README files.
