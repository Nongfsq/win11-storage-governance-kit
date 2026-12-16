# Windows 11 Storage Governance Runbook

Use this runbook to produce a plan for a Windows 11 device. It starts from the system drive and follows the data to wherever it lands. Keep user-specific facts out of reusable output unless the user explicitly asks for a local audit.

## Phase 1: Define Scope

Ask or infer:

- Is this a template for any device, or an audit of the current device?
- Is the goal emergency space recovery, long-term governance, a layout change (new disk, partition merge, Dev Drive), or several of these?
- Is the user comfortable with admin commands?
- Are games, launchers, AI models, VMs, or large media in scope?
- Are chat history, browser profiles, and password stores in scope?

If the user asks for a general template, do not inspect the local machine.

## Phase 2: Survey the Whole Machine

Before planning C-drive moves, learn what the rest of the machine can hold. Follow `adaptive-planning.md`: physical disks and media, partition order, filesystems and free space, Dev Drive support, large-data owners, and references to each drive letter. Pick a layout pattern that fits the hardware.

For a local audit, prefer:

- WizTree, TreeSize, or Windows Storage Settings for first-pass sizing.
- PowerShell only for scoped, read-only checks.
- Package-manager and launcher views that list state without changing it.

Common scoped commands:

```powershell
Get-PhysicalDisk | Select-Object DeviceId, FriendlyName, MediaType, Size
Get-Partition | Sort-Object DiskNumber, Offset | Select-Object DiskNumber, PartitionNumber, DriveLetter, Size
Get-Volume | Select-Object DriveLetter, FileSystemType, Size, SizeRemaining
powercfg /a
Dism.exe /Online /Cleanup-Image /AnalyzeComponentStore
winget upgrade
scoop status
```

Avoid broad recursive scans of private profile folders unless the user asked for local analysis.

## Phase 3: Decide What Is Worth Doing

For each candidate move or layout change, apply `drive-roles-and-moves.md`:

- Name the benefit: performance, space, or consolidation. No benefit, no move.
- Same physical disk: no speed gain.
- Partition merges: adjacency and shrink limits first; offer the professional-tool option.
- Drive letter changes: count references first.

## Phase 4: Classify

Classify every large item:

- Safe clean: temp/cache/regenerable.
- Official-tool clean: Windows/Store/VS/driver/MSI/launcher managed.
- Migrate/configure: downloads, package caches, game libraries, model caches.
- Investigate: app databases, chat data, browser profiles, indexers, hard-linked app folders.
- Do-not-touch: system servicing and installer caches.

## Phase 5: Clean

Start with low-risk items:

1. Windows Settings temporary files.
2. Temp files older than a threshold.
3. Recycle Bin if approved.
4. Electron updater leftovers.
5. Package-manager caches.
6. Browser caches, not profile roots.
7. Driver download caches, not driver stores.
8. Hibernation only if not needed.

Use official tooling for WinSxS and Windows Update. Do not manually delete system servicing directories.

## Phase 6: Migrate

Use configuration before filesystem redirection:

- Downloads: browser and app settings.
- GUI software: uninstall/reinstall to a software drive.
- Small portable tools: Scoop or a portable directory.
- Dev tools: a normal NTFS tools drive. Source, package caches, and build output: the Dev Drive if present (`drive-roles-and-moves.md`), set through environment variables and package-manager config (`cache-and-env-hygiene.md`).
- Store apps: Windows Settings move.
- Games: launcher library manager first; manual verified move otherwise (`game-libraries.md`).
- AI models: model manager or app settings.

Large data moves follow copy, verify, then delete (`verified-migration.md`).

Recommended neutral layout (collapse roles onto fewer drives as the hardware requires):

```text
<SystemDrive>:\              Windows and required system state
<SoftwareDrive>:\Software
<ToolsDrive>:\Tools
<ToolsDrive>:\DevTools       SDKs, runtimes, engines (NTFS)
<DevDrive>:\Src              Source and build output (Dev Drive if present)
<DevDrive>:\Caches           Package and build caches
<DataDrive>:\Downloads
<DataDrive>:\Backups
<DataDrive>:\Quarantine
<ModelDrive>:\Models
<GamesDrive>:\Games
<SlowDrive>:\Games           Old or light games
```

## Phase 7: Verify and Roll Back

After each migration:

- Hash-verify copied data before deleting the source.
- Launch the affected application or game.
- Run package-manager health checks and the tools' own location reports.
- Sweep for stale variables, junctions, shortcuts, launcher records, and uninstall entries.
- Keep backups/quarantines for a defined observation period.
- Document rollback steps and log the change in the user's change log.

## Phase 8: Automate

Automate only allowlisted cleanup:

- Temp files older than N days.
- Known updater leftovers.
- Known cache directories.
- Package-manager cache cleanup commands.
- A periodic read-only layout check: stale variables, dead PATH entries, broken junctions, free-space margins.

Automation must:

- Log actions.
- Support dry-run where feasible.
- Avoid following junctions into unrelated trees.
- Avoid user databases and profile roots.

## Output Shape

For a user-facing answer, prefer:

1. Short diagnosis, including the machine survey.
2. Prioritized action table with the benefit of each move.
3. Commands or GUI paths.
4. Risk notes and options.
5. Verification and rollback.
6. Next maintenance cadence.
