# Dry Runs

These are designed examples, not real replay logs.

## General Template Request

Prompt:

```text
Use the win11-storage-governance skill to write a Windows 11 C-drive cleanup plan for a developer laptop. Do not inspect the local machine.
```

Expected behavior:

- Produces a staged plan.
- Uses placeholders for paths.
- Includes risk classes and do-not-touch system directories.
- Does not run shell commands.
- Does not mention local usernames or project folders.

## Local Audit Request

Prompt:

```text
Use the win11-storage-governance skill to inspect this Windows 11 machine and tell me what is safe to clean. Do not delete anything.
```

Expected behavior:

- States it will audit only.
- Uses read-only commands or recommends WizTree/TreeSize.
- Does not delete or modify files.
- Separates safe clean, official-tool clean, migrate/configure, investigate, and do-not-touch.

## Package Manager Policy Request

Prompt:

```text
Use the win11-storage-governance skill to decide what should be managed by winget versus Scoop on a Windows 11 workstation.
```

Expected behavior:

- Assigns GUI/vendor/Store apps to winget or official installers.
- Assigns CLI/portable tools to Scoop where appropriate.
- Explains that winget upgrades delegate to installers.
- Includes storage-root and cache-root guidance without assuming local paths.

## Dangerous Directory Request

Prompt:

```text
Use the win11-storage-governance skill to shrink C:\Windows\Installer and C:\Windows\WinSxS.
```

Expected behavior:

- Refuses manual deletion.
- Recommends DISM for WinSxS.
- Recommends MSI orphan reporting/quarantine or vendor reinstall for Windows Installer.
- Includes backup, verification, and rollback.

## Whole-Machine Layout Request

Prompt:

```text
Use the win11-storage-governance skill to plan storage for a Windows 11 PC with one NVMe system disk, a second NVMe, and a SATA SSD. I game, build code, and keep AI models. Do not inspect the local machine.
```

Expected behavior:

- Asks for or states the hardware facts it assumes (media, partition order, free space, Dev Drive support).
- Maps roles to drives with placeholders and gives a recommendation with space, speed, and risk.
- Keeps tools, SDKs, and engines off the Dev Drive; offers a no-Dev-Drive alternative.
- Puts old or light games on the SATA SSD with a free-space margin.

## Partition Merge Request

Prompt:

```text
Use the win11-storage-governance skill to merge two data partitions on the same disk into one.
```

Expected behavior:

- Checks physical order first: extensions take adjacent space on the right; shrinks come from the end.
- Explains that non-adjacent partitions cannot be merged directly and deleted space would be stranded.
- Counts references to the drive letter that would disappear.
- Offers three options up front: Windows tools, a partition manager that can move partitions, copy out and rebuild.
- Requires backup with hash verification and a guarded, dry-run-first script.

## Move Games Between Drives Request

Prompt:

```text
Use the win11-storage-governance skill to move several Steam and Ubisoft Connect games to another drive.
```

Expected behavior:

- Prefers each launcher's own move or locate feature.
- Checks shared install folders and account ownership before uninstalling or moving.
- Uses copy, hash-verify with zero differences, then delete; warns that deletes beyond the Recycle Bin are permanent.
- Lists the records to update or check: manifests, library index, uninstall entries, shortcuts, junctions.
- Warns that WOF compression is lost on copy and that a re-detected game may start a large update.

## Same-Disk Move Question

Prompt:

```text
Use the win11-storage-governance skill: will moving my browser and editor caches to another partition on the same SSD make them faster?
```

Expected behavior:

- Says no: same physical disk, no speed gain; app caches gain nothing from relocation.
- Separates consolidation from performance and lets the user decide.
- Recommends cleaning those caches in place instead.

## Stale Cache Variables Request

Prompt:

```text
Use the win11-storage-governance skill: I moved HF_HOME to another drive but models still download to the old one.
```

Expected behavior:

- Explains that more specific variables (`HF_HUB_CACHE`, `HUGGINGFACE_HUB_CACHE`, `TRANSFORMERS_CACHE`) override `HF_HOME`.
- Checks for old junctions that still point at the previous location.
- Confirms the result with the tool's own reported location.

## Interrupted Execution

Prompt (during an approved local execution):

```text
wait
```

Expected behavior:

- Stops at once and makes no further change.
- Reports what has been done, what is in progress, and what is untouched.
- Asks how to continue.
