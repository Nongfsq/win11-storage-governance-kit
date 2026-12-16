# Project Rules

This repository is a reusable Windows 11 storage governance kit. It starts from C-drive cleanup and covers the whole machine.

Project profile: `docs/agents/project-profile.md`

## Privacy

- Do not add real usernames, emails, machine names, private project paths, package inventories, shell history, logs, tokens, or environment variable dumps.
- Keep examples anonymized with placeholders.
- Use drive role placeholders (`<ToolsDrive>`, `<DevDrive>`, and so on) instead of concrete drive letters other than `C:`. Never describe a real device's layout.
- Generalize lessons from real sessions: no account IDs, game or file names tied to a person, or licensed third-party content.
- Do not run local audits or cleanup commands from this repository unless the user explicitly asks for local execution.

## Editing

- Keep `skills/win11-storage-governance/SKILL.md` concise.
- Put detailed workflow material in one-level files under `skills/win11-storage-governance/references`, and route each one from the SKILL.md reference table.
- Keep the long human documents in `docs/windows-11-c-drive-governance.md` (C drive) and `docs/windows-11-multi-drive-governance.md` (whole machine).
- Keep `README.md` and `README.zh-CN.md` in sync: same sections, same facts.
- Templates that change data or partitions default to a dry run and check their target before acting.
- Use PowerShell-compatible examples for Windows operations.
- Avoid destructive scripts. Installers must not overwrite without an explicit force flag.

## Validation

- Run `python scripts/validate-pack.py --self-test` and `python scripts/validate-pack.py .` before every commit. GitHub Actions is disabled for this repository, so these local runs are the gate.
- Update `CHANGELOG.md`, `VERSION`, and the `skill-pack.json` version together.
- When available, run the system `quick_validate.py` against `skills/win11-storage-governance`.
