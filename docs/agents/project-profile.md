# Project Profile

Sourced facts for agents working in this repository. `AGENTS.md` rules outrank this file.

## Purpose

A public, reusable Windows 11 storage governance kit: one agent skill (`skills/win11-storage-governance`) plus human guides. It starts from C-drive cleanup and covers the whole machine (drive roles, verified migrations, game libraries, cache variables).

## Commands

| Task | Command |
| --- | --- |
| Validate the pack (entry command) | `python scripts/validate-pack.py .` |
| Validator self-test | `python scripts/validate-pack.py --self-test` |
| Skill format check (optional, needs PyYAML) | `uvx --with pyyaml python <codex skills>/.system/skill-creator/scripts/quick_validate.py skills/win11-storage-governance` |
| Install the skill locally | `pwsh -NoProfile -File scripts/install.ps1` (writes to the user's skills folder; not part of validation) |

CI: `.github/workflows/validate.yml` runs both validator commands when GitHub Actions is enabled for the repository. The owner keeps Actions disabled, so validation runs locally before each PR.

## Locations

| Artifact | Location |
| --- | --- |
| Skill entry | `skills/win11-storage-governance/SKILL.md` (at most 120 lines) |
| Skill detail | `skills/win11-storage-governance/references/*.md` (one level, each routed from SKILL.md) |
| Human guides (Chinese) | `docs/windows-11-c-drive-governance.md`, `docs/windows-11-multi-drive-governance.md` |
| Examples and evidence | `examples/` (designed dry runs, benchmark, replay log template) |
| Release notes | `CHANGELOG.md`; version in `VERSION` and `skill-pack.json` |
| Renovation dossiers | Not stored in the repository |

## Vocabulary

- Drive roles are placeholders: `<SystemDrive>` (C:), `<SoftwareDrive>`, `<ToolsDrive>`, `<DevDrive>`, `<DataDrive>`, `<GamesDrive>`, `<SlowDrive>`, `<ModelDrive>`. Concrete letters other than `C:` fail validation.
- Risk classes: safe clean, official-tool clean, migrate/configure, investigate, do-not-touch.
- Evidence labels: designed-dry-run, forward-test, real-replay.

## Not Applicable

- Script performance floor and code-quality standard: one validator script of about 250 lines that runs in well under a second; no build, no parallel jobs.
- Runtime performance, data persistence, design system, motion, assets: documentation-only pack.
