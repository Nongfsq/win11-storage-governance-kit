# Project Rules

This repository is a reusable Windows 11 storage governance kit, published as a portable Agent Skill. It starts from C-drive cleanup and covers the whole machine.

Project profile: `docs/agents/project-profile.md`

## Privacy

- Do not add real usernames, emails, machine names, private project paths, package inventories, shell history, logs, tokens, or environment variable dumps.
- Keep examples anonymized with placeholders.
- Use drive role placeholders (`<ToolsDrive>`, `<DevDrive>`, and so on) instead of concrete drive letters other than `C:`. Never describe a real device's layout.
- Generalize lessons from real sessions: no account IDs, game or file names tied to a person, or licensed third-party content.
- Do not run local audits or cleanup commands from this repository unless the user explicitly asks for local execution.

## Editing

- The kit is knowledge, not code. Do not add install scripts, helper scripts, or runtime dependencies for users; agents carry out the steps with the tools they already have.
- Commands in references are single-line examples of built-in or common tools. Describe checks in words; no multi-line script templates.
- Stay agent-neutral: no host-specific metadata files or wording that assumes one agent product.
- Write everything under `skills/` in English only; translations belong in `i18n/`.
- Keep `skills/win11-storage-governance/SKILL.md` concise (at most 120 lines) and route every reference from its table.
- Put detailed workflow material in one-level files under `skills/win11-storage-governance/references`. They are the source of truth; the long guides in `docs/` follow them.
- Keep `README.md` and the five translations in `i18n/` in sync: same sections, same prompts, same links. English is the semantic source; translations are written natively, not word for word.

## Validation

- Maintainer tooling is one std-only Rust program in `tools/validate`. Before every commit run:
  - `cargo test --manifest-path tools/validate/Cargo.toml`
  - `cargo run --manifest-path tools/validate/Cargo.toml -- .`
- GitHub Actions is disabled for this repository, so these local runs are the gate.
- Update `CHANGELOG.md` and `VERSION` together.
