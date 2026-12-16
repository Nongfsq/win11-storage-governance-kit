# Adaptive Planning

Read this at the start of any plan. Cleaning the system drive pushes data somewhere else, so the plan starts from the whole machine: which disks exist, what each is good at, and where moved data should land. The kit does not assume a fixed layout, a Dev Drive, or a particular set of apps. It surveys, picks a layout pattern that fits the hardware, and researches anything it does not cover.

## 1. Survey the Whole Machine First

Template mode: ask the user for these facts. Local audit mode (explicit request only): collect them read-only.

| Fact | Why it matters | Read-only source |
| --- | --- | --- |
| Physical disks, media type, size | Moves between partitions of one disk give no speed gain; slow media suits old games and archives | `Get-PhysicalDisk`, `Get-Disk` |
| Partition order per disk | Windows can only extend into adjacent space on the right | `Get-Partition -DiskNumber <n>` or Disk Management |
| Filesystem and free space | Dev Drive is ReFS; slow drives need free-space margin | `Get-Volume` |
| Dev Drive support and presence | Decides where source, package caches, and build output go | Settings > System > Storage > Disks & volumes; `fsutil devdrv query <DevDrive>:` |
| Large-data owners | Games, models, VMs, media often outweigh C-drive bloat | WizTree or TreeSize, launcher storage pages |
| References to each drive letter | Changing or merging a drive is costly when many things point at it | See `drive-roles-and-moves.md`, migration cost |

```powershell
Get-PhysicalDisk | Select-Object DeviceId, FriendlyName, MediaType, BusType, Size
Get-Partition | Sort-Object DiskNumber, Offset | Select-Object DiskNumber, PartitionNumber, DriveLetter, Offset, Size, Type
Get-Volume | Select-Object DriveLetter, FileSystemType, FileSystemLabel, Size, SizeRemaining
```

Do not record disk serial numbers or volume labels that name a person in reusable output.

## 2. Pick a Layout Pattern

Map roles to what the device has. Roles are placeholders such as `<ToolsDrive>` and `<DevDrive>`; the plan names real letters only for the active device.

| Hardware | Pattern |
| --- | --- |
| One SSD, one partition | Keep everything on C. Govern by folders (`C:\Tools`, a caches root) and by cleanup, not by moves. Offer a Dev Drive VHD only if the user builds code and has space. |
| One SSD, several partitions | Treat partitions as folders: moving between them gains no speed. Merge only if adjacency allows it and references are few. |
| SSD + HDD or SATA SSD | Fast disk: system, tools, dev caches, current games. Slow disk: downloads, archives, backups, old or light games, models read rarely. |
| Several NVMe disks | Split by role: system + tools; Dev Drive for source and caches; a games/large-data disk. Keep each disk under its free-space margin. |
| Dev Drive present | Source, package caches, build output on the Dev Drive; tools, SDKs, engines stay on NTFS. |
| No Dev Drive | Put source and caches on the fastest NTFS drive that is not C. Suggest a Dev Drive only when the user builds code often; it is optional, never required. |

When two patterns fit, present both with a recommendation and the space, speed, and risk of each.

## 3. Research What the Kit Does Not Cover

The references name common tools and launchers. For anything else, or when a version may have changed behavior:

1. Look for the vendor's supported method first: a settings page, a "move" or "locate" feature, a documented environment variable or config key.
2. Prefer current official documentation and release notes over forum posts. Note the date and version the source describes.
3. Confirm on the device with the tool's own report (for example `uv cache dir`, `pnpm store path`, `npm config get cache`, a launcher's storage page) before and after the change.
4. If no supported method exists, fall back to the safety model: classify the data, then copy, verify, and delete, or a junction only under the junction rule.
5. Say which parts came from research and which were verified on the device.

## 4. Learn From Each Run

Keep what was learned, without private data:

- Record device-specific facts (drive letters, chosen roles, references updated) in the user's own device profile or change log, outside this repository.
- Record reusable findings (a new supported env var, a launcher record that does not update after a move) in anonymized form. With the user's consent, propose adding them to this kit's references through a pull request.
- Log real sessions with `examples/replay-log-template.md`; never label a designed example as a real replay.

## 5. Re-plan When Facts Change

Re-run the survey after adding or replacing a disk, enabling a Dev Drive, a major Windows upgrade, or a launcher change. A plan made for different hardware is a draft, not a decision.
