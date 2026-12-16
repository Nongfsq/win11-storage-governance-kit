# Verified Migration

Read this before copying, moving, or deleting large data, editing the registry, or changing partitions. Commands are single-line examples of built-in or common tools; use any equivalent the agent has. Nothing here should run until the user has approved the step.

## 1. Copy, Verify, Then Delete

Never move large data in one step. A one-step move that fails halfway leaves two partial copies.

1. Close the owning app or launcher.
2. Copy to the target.
3. Verify every file by hash, with zero differences.
4. Only then delete the source, after telling the user how it will be deleted (section 2).

Copy with a tool that skips junctions, so it does not follow links into other trees, and logs failures:

```text
robocopy "<Source>" "<Target>" /E /COPY:DAT /DCOPY:DAT /XJ /R:1 /W:1 /NP /LOG:"<DataDrive>:\Backups\logs\copy-<name>.log"
```

robocopy exit codes 0-7 mean success; 8 or higher means failures.

Verify by comparing every file's size and hash on both sides, and require zero missing and zero different files. `rclone check "<Source>" "<Target>" --one-way` does this in one command; any other tool that hashes every file is fine.

A check that finishes instantly on a large tree did not hash anything. Treat it as not verified.

## 2. Deleting the Source

- Prefer the Recycle Bin. A deletion larger than the Recycle Bin's capacity for that drive is permanent; say so and get explicit confirmation first.
- Prefer quarantine (rename or move to `<DataDrive>:\Quarantine`) when the data is not plainly regenerable, and keep it for an observation period.
- Write one line in the user's change log before each uninstall or delete: what, where, why, how to restore.

## 3. Hard Links

Some apps reuse files through NTFS hard links (for example after an in-place major-version upgrade). Then:

- Deleting one folder frees only the files no other name points to; expect less space back than the folder size shows.
- A plain copy duplicates hard-linked files, so the copy can be much larger than the source used on disk.

Check before estimating: `fsutil hardlink list "<File>"`. Prefer the app's own storage-location setting over moving such folders by hand.

## 4. Guarded Scripts

Any automation that changes partitions, deletes data, or rewrites records must check its target first and abort on any mismatch, touching nothing:

1. Confirm the identity of the target: disk model, disk number, partition count, partition number, drive letter, all as recorded in the approved plan.
2. Confirm the data copy was verified with zero differences.
3. Default to a dry run that prints what would change; act only on an explicit execute flag or the user's go-ahead.
4. Make all checks before the first change; never leave a partial run.
5. Report what was done.

Prefer doing these steps interactively with the user over writing a script. Write a script only when the user asks for one.

## 5. Registry Changes

Back up before editing, to a fixed location:

```text
reg export "<HKLM or HKCU key>" "<DataDrive>:\Backups\registry\<name>-<date>.reg" /y
```

Restore with `reg import "<file>.reg"`.

## 6. File Compression (WOF) Is Lost on Copy

Files compressed with `compact /exe` or a front end such as CompactGUI are stored with Windows Overlay Filter compression. Copying them (robocopy, Explorer, most tools) writes them uncompressed, so the target needs the full uncompressed size. Re-compress at the target:

```text
compact /c /s /i /exe:xpress8k "<Target>\*"
```

`compact /s /q "<Target>\*"` reports the ratio.

When the ratio is close to 1.0, compression is not worth it for that folder.

## 7. Execution Pitfalls on Windows

- **Console selection mode.** Clicking inside an elevated console window starts text selection (the title shows "Select") and pauses the running script. Warn the user before a UAC prompt not to click inside the window; when a script seems stuck, check the window title first.
- **Quotes in paths.** Paths with apostrophes or brackets break commands assembled as quoted strings. Pass paths as separate, literal arguments instead of splicing them into a command string.
- **Packaged app redirection.** Inside an MSIX-packaged app, writes to `%APPDATA%` can be redirected into the package's private `LocalCache` folder, invisible from outside. Edit shared config files from a normal shell outside the packaged app.
- **Long runs.** Log to a file and show only errors and the tail; large copies outlive a chat turn.
