# Windows 11 Storage Governance Kit

[中文文档](README.zh-CN.md) | English

A Codex Skills kit for Windows 11 storage: it starts with system-drive bloat and follows the data to the rest of the machine.

This project turns a practical Windows 11 storage workflow into a reusable agent skill and reference runbooks. The core idea is not simply to delete files. It is to govern storage: classify what is safe to clean, move large regenerable caches away from `C:`, decide which drive each kind of data belongs on, move it with verification, and keep Windows-managed directories under official maintenance paths.

## What Problem It Solves

Windows 11 machines often accumulate tens or hundreds of gigabytes under:

- `%TEMP%`, `C:\Windows\Temp`, update caches, and delivery optimization data.
- `AppData\Local` and `AppData\Roaming`.
- Electron updater leftovers and browser profile caches.
- `C:\Windows\Installer`, WinSxS, WindowsApps, and other system-managed stores.
- winget, Scoop, npm, pip, NuGet, Rust, Playwright, Puppeteer, Hugging Face, and Torch caches.
- NVIDIA/DirectX shader caches, game launchers, AI models, and developer SDKs.

Most cleanup guides treat these as isolated junk folders. That is not enough. The same bloat returns unless the machine has a storage policy.

This kit provides that policy.

## From the C Drive to the Whole Machine

Cleaning `C:` pushes data somewhere else. If the plan only looks at `C:`, it is easy to move caches to a partition on the same disk (no speed gain), put SDKs on a Dev Drive, strand space while merging partitions, or leave launchers and environment variables pointing at old paths. So the skill surveys the whole machine first and adapts to it:

- **Survey first.** Physical disks, media, partition order, free space, Dev Drive support, and who owns the large data.
- **Adaptive layout.** Patterns for one SSD, SSD plus HDD, several NVMe disks, with or without a Dev Drive. Drive roles (`<ToolsDrive>`, `<DevDrive>`, `<GamesDrive>`, ...) map to whatever letters the device has.
- **Worth-it check.** Every move names its benefit: performance, space, or consolidation.
- **Verified moves.** Copy, hash-verify with zero differences, then delete; guarded, dry-run-first scripts for partitions.
- **Games and launchers.** Steam, Epic, EA, Ubisoft Connect, and Xbox library moves, shared installs, account ownership, stale records.
- **Cache hygiene.** More specific environment variables that override general ones, stale junctions, one copy of each tool on PATH.
- **Research and learn.** For tools the kit does not cover, the agent looks up current official documentation, confirms on the device, and records anonymized findings.

## Core Principles

- **Observe before deleting.** Find the real large directories first.
- **Classify by risk.** Cache, app data, installer cache, system servicing data, and user files require different treatment.
- **Use official tools first.** WinSxS, Windows Update, Store/UWP apps, Visual Studio, drivers, and MSI repair should not be handled by blind filesystem deletion.
- **Migrate what will grow again.** Developer caches, package caches, downloads, models, game libraries, and shader caches should have explicit non-system locations.
- **Do not move whole system state.** Do not junction `C:\Windows\Installer`, `C:\Windows\WinSxS`, `C:\Program Files\WindowsApps`, the whole user profile, the whole `AppData`, or the whole `ProgramData`.
- **Move only with a reason, and verify.** Name the benefit; copy, hash-verify, then delete.
- **Protect privacy.** The skill defaults to template-only planning and does not inspect local user folders, registry, environment variables, logs, or package inventories unless explicitly asked.

## Repository Layout

```text
.
├── docs/
│   ├── windows-11-c-drive-governance.md
│   ├── windows-11-multi-drive-governance.md
│   ├── agents/project-profile.md
│   ├── compatibility.md
│   ├── trigger-tuning.md
│   └── ...
├── examples/
│   ├── dry-runs.md
│   ├── usage-benchmark.md
│   └── replay-log-template.md
├── scripts/
│   ├── install.ps1
│   └── validate-pack.py
├── skills/
│   └── win11-storage-governance/
│       ├── SKILL.md
│       ├── agents/openai.yaml
│       └── references/
├── README.md
├── README.zh-CN.md
├── skill-pack.json
└── VERSION
```

## The Skill

Skill name:

```text
win11-storage-governance
```

Use it when the user asks about:

- Windows 11 C-drive bloat.
- `AppData`, `C:\Windows\Installer`, WinSxS, or WindowsApps.
- winget versus Scoop.
- Moving package-manager, developer, AI, browser, or shader caches.
- Designing a recurring cleanup policy.
- Deciding drive roles across several disks, and whether a Dev Drive is worth it.
- Merging, shrinking, or extending partitions, or retiring a drive letter.
- Moving games between drives and launcher libraries.
- Fixing caches that still land on the old drive after a move.
- Creating a safe plan for one Windows 11 device or a fleet of similar devices.

The skill is intentionally concise. Detailed logic lives in `skills/win11-storage-governance/references/`:

- `adaptive-planning.md`: whole-machine survey, layout patterns, research and learning.
- `safety-model.md`: deletion, migration, and partition red lines and risk categories.
- `runbook.md`: staged procedure from scope to automation.
- `drive-roles-and-moves.md`: drive roles, worth-it check, Dev Drive scope, partition feasibility, migration cost.
- `verified-migration.md`: copy-verify-delete, guarded scripts, registry backup, hard links, WOF compression, Windows pitfalls.
- `game-libraries.md`: launcher moves, shared installs, account ownership, post-move sweep.
- `cache-and-env-hygiene.md`: cache variables, junctions, PATH, tool self-reports.
- `agent-conduct.md`: stopping, honesty about reasons, presenting options.
- `device-profile-template.md`: reusable profile for another device.

Human guides (Chinese): `docs/windows-11-c-drive-governance.md` (C drive) and `docs/windows-11-multi-drive-governance.md` (whole machine).

## Install the Codex Skill

From the repository root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1
```

Install to a custom skills root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1 -DestinationRoot "C:\Users\<User>\.codex\skills"
```

Overwrite an existing installed copy:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Force
```

## Example Prompt

```text
Use $win11-storage-governance to create a safe Windows 11 C-drive cleanup and storage migration plan for a developer workstation. Do not inspect the local machine.
```

For the whole machine:

```text
Use $win11-storage-governance to plan where data should live on a Windows 11 PC with two NVMe disks and a SATA SSD, used for games and code. Do not inspect the local machine.
```

For a local audit, be explicit:

```text
Use $win11-storage-governance to inspect this Windows 11 machine and report what is safe to clean. Do not delete anything.
```

## Validation

Validate the pack, and check that the validator still catches known defects:

```powershell
python .\scripts\validate-pack.py --self-test
python .\scripts\validate-pack.py .
```

The validator checks required files, that every reference is routed from `SKILL.md`, that `VERSION`, `skill-pack.json`, and `CHANGELOG.md` agree, that both READMEs keep the same sections, and that no private details or concrete drive letters other than `C:` slip in. Validation runs locally; the included GitHub workflow runs the same commands only where GitHub Actions is enabled.

Validate the skill with Codex's system skill validator when available:

```powershell
python C:\Users\<User>\.codex\skills\.system\skill-creator\scripts\quick_validate.py .\skills\win11-storage-governance
```

If your Python environment does not have `PyYAML`, run the validator through your preferred isolated tool runner, for example:

```powershell
uvx --with pyyaml python C:\Users\<User>\.codex\skills\.system\skill-creator\scripts\quick_validate.py .\skills\win11-storage-governance
```

## Safety Notice

This project is conservative by design. It will not recommend manual deletion of Windows servicing stores or installer caches. In particular:

- Do not manually delete `C:\Windows\Installer`.
- Do not manually delete `C:\Windows\WinSxS`.
- Do not manually move `C:\Program Files\WindowsApps`.
- Do not junction the whole `AppData`, user profile, or `ProgramData`.
- Do not delete a source before its copy is hash-verified; deletions larger than the Recycle Bin are permanent.
- Do not run partition changes without checking adjacency, shrink limits, and a backup.

For high-risk areas, use official tools, vendor uninstallers, repair utilities, quarantine workflows, and rollback plans.

## Support

If this project is useful to you, you can buy me a coffee.

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## License

MIT License.
