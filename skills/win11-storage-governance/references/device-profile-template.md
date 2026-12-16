# Device Profile Template

Use this template to adapt the Windows 11 storage governance plan to a specific device without leaking private data into reusable docs. Fill the hardware section first: the drive roles depend on it.

## Privacy Boundary

Fill this profile only for the active user/device and keep it out of public examples unless anonymized.

Do not include:

- Real usernames.
- Machine names.
- Account emails or account IDs (launcher, store, or cloud accounts).
- Private project paths or private file names.
- Full package inventories.
- Shell history.
- Authentication or token paths.
- Chat database paths.
- Disk serial numbers.

## Hardware and Partitions

Record physical order. Partition merges and extensions depend on it (see `drive-roles-and-moves.md`).

```yaml
physical_disks:
  - id: "<disk number>"
    media: "<NVMe | SATA SSD | HDD | USB>"
    size: "<capacity>"
    partitions_in_order:        # left to right, as Disk Management shows them
      - "<role or system partition> (<filesystem>, <size>, <free>)"
      - "<Recovery>"
      - "<unallocated, if any>"
dev_drive_supported: "<yes | no | unknown>"   # Windows 11 build with Dev Drive
dev_drive_present: "<yes | no>"
```

## Device Summary

```yaml
device:
  purpose: "<general | work | gaming | dev | ai | mixed>"
  windows_version: "<Windows 11 version/build if known>"
  admin_available: "<yes | no | sometimes>"
  backup_available: "<yes | no | partial>"

drives:                         # roles map to drive letters per device
  system: "C:"
  software: "<SoftwareDrive>:\\Software"
  tools: "<ToolsDrive>:\\Tools"
  dev_tools: "<ToolsDrive>:\\DevTools"
  source_and_builds: "<DevDrive>:\\Src"      # Dev Drive if present, else a fast NTFS drive
  dev_caches: "<DevDrive>:\\Caches"
  downloads: "<DataDrive>:\\Downloads"
  backups: "<DataDrive>:\\Backups"
  quarantine: "<DataDrive>:\\Quarantine"
  games: "<GamesDrive>:\\Games"
  old_or_light_games: "<SlowDrive>:\\Games"
  models: "<ModelDrive>:\\Models"

game_launchers:
  steam: "<used | not used>"
  epic: "<used | not used>"
  ea_app: "<used | not used>"
  ubisoft_connect: "<used | not used>"
  xbox_app: "<used | not used>"
  other: "<name or none>"

package_managers:
  winget: "<used | not used | unknown>"
  scoop: "<used | not used | unknown>"
  chocolatey: "<used | not used | unknown>"
  npm_global: "<used | not used | unknown>"
  python_tools: "<uv | pipx | pip | conda | unknown>"

high_value_user_data:
  browser_profiles: "<protect | can rebuild | unknown>"
  chat_history: "<protect | backed up | unknown>"
  cloud_sync: "<OneDrive/Dropbox/etc or none>"
  password_stores: "<protect | unknown>"
  ai_models: "<protect | can redownload | unknown>"
```

## Drive Layout Recommendation

Use this as a neutral model. Collapse roles onto fewer drives when the device has fewer disks (see the layout patterns in `adaptive-planning.md`):

```text
C:\                            Windows and required system state
<SoftwareDrive>:\Software      GUI software installed outside C when supported
<ToolsDrive>:\Tools            Portable tools and Scoop
<ToolsDrive>:\DevTools         SDKs, language runtimes, engines, developer tools (NTFS)
<DevDrive>:\Src                Source repositories and build output (Dev Drive when present)
<DevDrive>:\Caches             Package caches and build caches
<DataDrive>:\Downloads         Browser/download-manager output
<DataDrive>:\Backups           Backups, registry exports, rollback archives
<DataDrive>:\Quarantine        Temporary quarantine before deletion
<ModelDrive>:\Models           AI models and large generated assets
<GamesDrive>:\Games            Current, demanding games and shader caches
<SlowDrive>:\Games             Older or light games (SATA SSD or HDD)
```

## Decision Checklist

For every large directory, on C or elsewhere:

```text
Path:
Approx size:
Owner app/service:
Data type: cache | installer cache | app database | game install | user files | logs | unknown
Risk class: safe clean | official-tool clean | migrate/configure | investigate | do-not-touch
Benefit of moving: performance | space | consolidation | none
Same physical disk as target: yes | no
References to update (env vars, PATH, tasks, services, launcher records):
Backup needed:
Official move/cleanup available:
Proposed action:
Verification (hash check, app launch, tool self-report):
Rollback:
```

## Example Anonymized Profile

```yaml
device:
  purpose: "mixed dev/gaming/AI workstation"
  admin_available: "yes"
  backup_available: "partial"

physical_disks:
  - id: "0"
    media: "NVMe"
    partitions_in_order: ["EFI", "C: system", "Recovery", "<ToolsDrive> NTFS", "<DevDrive> ReFS Dev Drive"]
  - id: "1"
    media: "NVMe"
    partitions_in_order: ["<GamesDrive> NTFS"]
  - id: "2"
    media: "SATA SSD"
    partitions_in_order: ["<SlowDrive> NTFS"]

drives:
  system: "C:"
  software: "<SoftwareDrive>:\\Software"
  tools: "<ToolsDrive>:\\Tools"
  dev_tools: "<ToolsDrive>:\\DevTools"
  dev_caches: "<DevDrive>:\\Caches"
  downloads: "<DataDrive>:\\Downloads"
  backups: "<DataDrive>:\\Backups"
  quarantine: "<DataDrive>:\\Quarantine"
  games: "<GamesDrive>:\\Games"
  models: "<ModelDrive>:\\Models"
```
