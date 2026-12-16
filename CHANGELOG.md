# Changelog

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
