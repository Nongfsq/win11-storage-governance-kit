---
name: win11-storage-governance
description: Create safe, privacy-preserving Windows 11 storage plans that start from C-drive cleanup and cover where the data lands - drive roles, Dev Drive scope, partition merges, verified copy-then-delete migrations, game library moves across launchers, cache environment variables, and recurring maintenance. Use when the user asks about a full Windows 11 C drive, disk bloat, AppData, WinSxS, Windows Installer, WindowsApps, winget, Scoop, dev caches, Dev Drive, merging or resizing partitions, moving games between drives, Steam or other launcher libraries, stale junctions or cache variables, or storage layout across one or many Windows 11 devices.
---

# Win11 Storage Governance

The system drive is the entry point; the whole machine is the scope. Cleaning C pushes data to other drives, so plan where it lands before moving anything.

## Workflow

1. Clarify scope: template-only, audit-only, or execute-on-this-device. Default to template-only unless the user explicitly asks to inspect or change the local machine.
2. Survey the whole machine and pick a layout pattern that fits its hardware: `references/adaptive-planning.md`. Never assume a Dev Drive or a fixed set of drives.
3. Load `references/safety-model.md` before recommending deletion, junctions, package-manager changes, or environment-variable changes.
4. Load the topic references the request needs (router below).
5. Produce a staged plan: survey, decide, classify, clean, migrate, verify, automate, roll back.

## Reference Router

| Read when | File |
| --- | --- |
| Starting any plan; unknown tool or launcher; new hardware | `references/adaptive-planning.md` |
| Before any deletion, junction, or config change | `references/safety-model.md` |
| Full plan, checklist, or remediation sequence | `references/runbook.md` |
| Moving data between drives, partition merge or resize, drive letter change, Dev Drive | `references/drive-roles-and-moves.md` |
| Copying or deleting large data, guarded scripts, registry edits, WOF compression | `references/verified-migration.md` |
| Uninstalling or moving games, launcher records | `references/game-libraries.md` |
| Cache relocation, environment variables, PATH, junctions | `references/cache-and-env-hygiene.md` |
| Local audit or execution; presenting options | `references/agent-conduct.md` |
| Reusable profile for another device | `references/device-profile-template.md` |

## Privacy Rules

- Do not read `%USERPROFILE%`, `AppData`, registry hives, package-manager state, shell history, environment variables, launcher records, or local project folders unless the user explicitly requests a local audit/execution.
- Do not copy personal paths, usernames, machine names, account IDs, package lists, logs, or environment values into reusable templates.
- Use role placeholders such as `<User>`, `<ToolsDrive>`, `<DevDrive>`, `<DataDrive>`, `<GamesDrive>`, and `<ModelDrive>`. Name real drive letters only for the device being audited.

## Safety Gates

- Never recommend manually deleting or junctioning `C:\Windows\Installer`, `C:\Windows\WinSxS`, `C:\Program Files\WindowsApps`, the whole `AppData`, the whole user profile, or the whole `ProgramData`.
- Prefer official tools for Windows Update, WinSxS, Store/UWP apps, Visual Studio, drivers, MSI repair, and launcher library moves.
- Name the benefit (performance, space, or consolidation) before proposing a move; same-disk moves and app-cache moves usually have none.
- Move large data as copy, hash-verify with zero differences, then delete. Deletions larger than the Recycle Bin are permanent and need explicit confirmation.
- Before partition or drive-letter changes, check physical adjacency, shrink limits, and how many references point at the drive.
- Use junctions only for clearly regenerable caches, with backup, testing, and rollback steps.
- For chat apps, browsers, password stores, databases, and device-bound app state, separate cache from user data before suggesting cleanup.
- For destructive commands, present a dry run or staged quarantine unless the user explicitly asks to execute and the target is already classified.

## Output Contract

For a plan, include:

- The machine survey or the facts assumed, and the layout pattern chosen.
- Risk classification: safe clean, official-tool clean, migrate/configure, investigate, do-not-touch.
- For each move: the benefit, the target role, and the references to update.
- Options with a recommendation and the space, speed, and risk of each.
- Concrete paths using placeholders unless doing an explicit local audit.
- Commands only where they are safe and scoped; otherwise GUI or official-tool instructions.
- Verification (hash check, app launch, tool self-report) and rollback steps.
- A recurrence plan that uses allowlists and age thresholds instead of broad deletion.

For local execution, include what will be inspected, what will be changed, quarantined, or left untouched, and afterwards a summary of actions, verification results, and remaining risks. Stop at once when the user says to wait.
