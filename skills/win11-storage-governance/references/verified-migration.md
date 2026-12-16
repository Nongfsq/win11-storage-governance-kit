# Verified Migration

Read this before copying, moving, or deleting large data, editing the registry, or running a script that changes partitions. Every template here defaults to a dry run; it changes nothing until the user passes an explicit switch.

## 1. Copy, Verify, Then Delete

Never move large data in one step. A one-step move that fails halfway leaves two partial copies.

1. Close the owning app or launcher.
2. Copy to the target.
3. Verify every file by hash, with zero differences.
4. Only then delete the source, after telling the user how it will be deleted (section 2).

```powershell
# Copy. /XJ skips junctions so the copy does not follow links into other trees.
robocopy "<Source>" "<Target>" /E /COPY:DAT /DCOPY:DAT /XJ /R:1 /W:1 /NP /LOG:"<DataDrive>:\Backups\logs\copy-<name>.log"
# robocopy exit codes 0-7 mean success; 8 or higher means failures.

# Verify with rclone (both sides local, compares size and hash):
rclone check "<Source>" "<Target>" --one-way
```

Without rclone, compare hashes in PowerShell:

```powershell
param([Parameter(Mandatory)][string]$Source, [Parameter(Mandatory)][string]$Target)
$Source = (Resolve-Path -LiteralPath $Source).ProviderPath
$Target = (Resolve-Path -LiteralPath $Target).ProviderPath
$diff = Get-ChildItem -LiteralPath $Source -Recurse -File | ForEach-Object {
    $rel = $_.FullName.Substring($Source.Length).TrimStart('\')
    $dst = Join-Path $Target $rel
    if (-not (Test-Path -LiteralPath $dst)) { "MISSING $rel"; return }
    if ((Get-FileHash -LiteralPath $_.FullName).Hash -ne (Get-FileHash -LiteralPath $dst).Hash) { "DIFF $rel" }
}
if ($diff) { $diff; throw "Verification failed: $(@($diff).Count) differences" }
"Verified: 0 differences"
```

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

A script that changes partitions, deletes data, or rewrites records must check its target first and abort on any mismatch, touching nothing:

```powershell
param([switch]$Execute)
$ErrorActionPreference = 'Stop'
$expect = @{ DiskNumber = <n>; FriendlyName = '<disk model>'; PartitionCount = <count>; PartitionNumber = <p>; Letter = '<Letter>' }

$disk  = Get-Disk -Number $expect.DiskNumber
$parts = @(Get-Partition -DiskNumber $expect.DiskNumber)
$part  = $parts | Where-Object PartitionNumber -eq $expect.PartitionNumber
if ($disk.FriendlyName -ne $expect.FriendlyName) { throw "Disk model mismatch: $($disk.FriendlyName)" }
if ($parts.Count -ne $expect.PartitionCount)     { throw "Partition count mismatch: $($parts.Count)" }
if ("$($part.DriveLetter)" -ne $expect.Letter)    { throw "Drive letter mismatch: $($part.DriveLetter)" }
if (-not (Test-Path -LiteralPath '<verification receipt showing 0 differences>')) { throw 'Data copy not verified' }

if (-not $Execute) { "Dry run: would remove partition $($expect.PartitionNumber) on disk $($expect.DiskNumber)"; return }
Remove-Partition -DiskNumber $expect.DiskNumber -PartitionNumber $expect.PartitionNumber -Confirm:$false
```

Rules for such scripts: dry run by default; every identity check before any change; no partial runs; print what was done.

## 5. Registry Changes

Back up before editing, to a fixed location:

```powershell
reg export "<HKLM or HKCU key>" "<DataDrive>:\Backups\registry\<name>-<yyyyMMdd>.reg" /y
```

Restore with `reg import "<file>.reg"`.

## 6. File Compression (WOF) Is Lost on Copy

Files compressed with `compact /exe` or a front end such as CompactGUI are stored with Windows Overlay Filter compression. Copying them (robocopy, Explorer, most tools) writes them uncompressed, so the target needs the full uncompressed size. Re-compress at the target:

```powershell
compact /c /s /i /exe:xpress8k "<Target>\*"
compact /s /q "<Target>\*"     # report the ratio
```

When the ratio is close to 1.0, compression is not worth it for that folder.

## 7. Execution Pitfalls on Windows

- **Console selection mode.** Clicking inside an elevated console window starts text selection (the title shows "Select") and pauses the running script. Warn the user before a UAC prompt not to click inside the window; when a script seems stuck, check the window title first.
- **Quotes in paths.** Paths with apostrophes break `pwsh -Command '...'` strings. Write the command to a `.ps1` file and pass paths with `-LiteralPath`.
- **Packaged app redirection.** Inside an MSIX-packaged app, writes to `%APPDATA%` can be redirected into the package's private `LocalCache` folder, invisible from outside. Edit shared config files from a normal shell outside the packaged app.
- **Long runs.** Log to a file and show only errors and the tail; large copies outlive a chat turn.
