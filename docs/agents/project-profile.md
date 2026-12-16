# Project Profile

Sourced facts for agents working in this repository. `AGENTS.md` rules outrank this file.

## Purpose

A public, reusable Windows 11 storage governance kit: one portable Agent Skill (`skills/win11-storage-governance`) plus human guides. It starts from C-drive cleanup and covers the whole machine (drive roles, verified migrations, game libraries, cache variables). Users need nothing but an agent: the README gives a link and a prompt.

## Commands

| Task | Command |
| --- | --- |
| Validator tests (includes a full-repository check) | `cargo test --manifest-path tools/validate/Cargo.toml` |
| Validate the repository (entry command) | `cargo run --manifest-path tools/validate/Cargo.toml -- .` |

The validator uses only the Rust standard library. It checks required files, `SKILL.md` frontmatter and reference routing, `VERSION` against `CHANGELOG.md`, README parity and language switchers across six languages, and privacy patterns (concrete drive letters, user profile paths, emails, Steam account IDs, concrete app manifests, timestamped names).

CI: `.github/workflows/validate.yml` runs both commands when GitHub Actions is enabled. The owner keeps Actions disabled, so validation runs locally before each PR.

## Locations

| Artifact | Location |
| --- | --- |
| Skill entry | `skills/win11-storage-governance/SKILL.md` |
| Skill detail (source of truth) | `skills/win11-storage-governance/references/*.md` |
| READMEs | `README.md` (English, semantic source); `i18n/README.{zh-CN,zh-TW,ja,ko,es}.md` |
| Human guides (Chinese) | `docs/windows-11-c-drive-governance.md`, `docs/windows-11-multi-drive-governance.md`; index in `docs/README.md` |
| Examples and evidence | `examples/` |
| Maintainer tool | `tools/validate/` |
| Release notes and version | `CHANGELOG.md`, `VERSION`; releases are git tags `v<VERSION>` |
| Renovation dossiers | Not stored in the repository |

## Vocabulary

- Drive roles are placeholders: `<SystemDrive>` (C:), `<SoftwareDrive>`, `<ToolsDrive>`, `<DevDrive>`, `<DataDrive>`, `<GamesDrive>`, `<SlowDrive>`, `<ModelDrive>`.
- Risk classes: safe clean, official-tool clean, migrate/configure, investigate, do-not-touch.
- Evidence labels: designed-dry-run, forward-test, real-replay.

## Not Applicable

- Script performance and code-quality standards beyond the validator's tests: one small std-only program, no build pipeline, no parallel jobs.
- Runtime performance, data persistence, design system, motion, assets: documentation-only kit.
