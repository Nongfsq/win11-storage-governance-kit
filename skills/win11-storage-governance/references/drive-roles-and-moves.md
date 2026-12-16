# Drive Roles and Moves

Read this before proposing to move data between drives, merge or resize partitions, change a drive letter, or set up a Dev Drive.

## 1. Is the Move Worth It?

State the benefit before proposing a move. Valid benefits:

- **Performance.** Noticeable mainly for many-small-file workloads (source trees, package caches, build output) moving to faster media or to a Dev Drive. Moving between two partitions of the same physical disk gives no speed gain.
- **Space.** The source drive is short of space, or the target drive has room the source lacks.
- **Consolidation.** One known home per data type is a reasonable goal on its own. Say it is for order, not speed, and let the user weigh it.

If no benefit can be named, do not move it. In particular, ordinary app caches (browsers, editors, chat apps, sync clients) gain nothing from a move and add a link that can break; leave them in place and clean them instead.

## 2. Role Design

| Role | Holds | Filesystem |
| --- | --- | --- |
| `<SystemDrive>` (C:) | Windows, drivers, apps that only install to C, servicing stores | NTFS |
| `<SoftwareDrive>` | GUI software installed outside C when the installer supports it | NTFS |
| `<ToolsDrive>` | Portable tools, Scoop, SDKs, language runtimes, engines, IDEs | NTFS |
| `<DevDrive>` | Source repositories, package caches, build output, build temp | ReFS Dev Drive, or fast NTFS without one |
| `<DataDrive>` | Downloads, backups, registry exports, quarantine, archives | NTFS |
| `<GamesDrive>` | Current and demanding games, shader caches | NTFS |
| `<SlowDrive>` | Old or light games, archives, rarely read models | NTFS |
| `<ModelDrive>` | AI models and large generated assets | NTFS |

Roles can share a drive. Keep one owner per role so every tool has one obvious home.

## 3. Dev Drive Scope

- Put on a Dev Drive: source code, package caches, build output and intermediate files.
- Keep off a Dev Drive: developer tools, SDKs, compilers, engines, IDEs. Microsoft recommends this; Defender runs in performance mode on a trusted Dev Drive and scans less eagerly, so executables you install and run belong on a normal NTFS volume.
- A Dev Drive is optional. Without one, use the fastest NTFS drive that is not C for source and caches.
- Creating a Dev Drive needs unallocated space or a VHD file and admin rights. Check the Windows build supports it before planning one.

## 4. Partition Merge and Resize Feasibility

Windows' own tools (Disk Management, `diskpart`, `Resize-Partition`) have two limits:

- **Extend** only into unallocated space immediately to the right of the partition, on the same disk.
- **Shrink** only from the end of the partition.

Consequences:

- Two partitions with another partition between them cannot be merged directly. Deleting one leaves its space stranded where no neighbor can absorb it.
- Space freed by shrinking C usually lands between C and the recovery partition, where no data partition can use it.
- A partition at the end of a disk cannot grow without rebuilding it or moving the partitions before it.

Before planning a target size:

```powershell
# Requires an elevated PowerShell session.
Get-Partition -DiskNumber <n> | Sort-Object Offset | Select-Object PartitionNumber, DriveLetter, Offset, Size, Type
Get-PartitionSupportedSize -DriveLetter <Letter>
```

`SizeMin` is often held up by unmovable files such as the NTFS change journal (`$UsnJrnl`), the page file, the hibernation file, or shadow copies. Plan the target above `SizeMin` with margin, not at it.

Offer the options up front, not only when asked:

| Option | Speed | Risk |
| --- | --- | --- |
| Windows tools, adjacent space only | Fast | Low; only works when the layout allows |
| Third-party partition manager that can move partitions (for example a commercial partition tool or bootable live media) | Hours for large partitions, data moved in place | Medium; a power loss mid-move can corrupt the volume, so back up first |
| Copy data out, delete and recreate partitions, copy back | Two full copies | Low for data if copies are hash-verified; needs temporary space |

## 5. Migration Cost of a Drive Letter

Changing, merging, or retiring a drive letter breaks everything that points at it. Count references first (read-only, local audit only):

```powershell
$letter = '<Letter>:'
[Environment]::GetEnvironmentVariables('User').GetEnumerator()    | Where-Object { "$($_.Value)" -like "*$letter*" }
[Environment]::GetEnvironmentVariables('Machine').GetEnumerator() | Where-Object { "$($_.Value)" -like "*$letter*" }
($env:Path -split ';') | Where-Object { $_ -like "$letter*" }
Get-ScheduledTask | Where-Object { $_.Actions.Execute -like "$letter*" } | Select-Object TaskName
Get-CimInstance Win32_Service | Where-Object { $_.PathName -like "*$letter*" } | Select-Object Name
```

Also search config files and scripts the user maintains (for example with `rg -l "<Letter>:\\\\"`), shortcuts, launcher library records, and junction targets. When the count is high, a merge or letter change is expensive; say so and compare it with the benefit from section 1.

## 6. Placement Rules

- Slow media (SATA, HDD) holds old or light games, archives, and backups. Keep at least about 10% free.
- Keep fast drives under their free-space margin too; full SSDs slow down and block updates.
- A game or launcher that re-detects an install may start a real update immediately. Leave room for it on the target drive.
