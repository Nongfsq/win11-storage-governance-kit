# Safety Model

Use this model before recommending deletion, migration, environment changes, package-manager changes, or recurring cleanup on Windows 11.

## Default Stance

- Prefer inspection and classification before cleanup.
- Prefer official app/system tools before filesystem surgery.
- Prefer migration by configuration before junctions.
- Prefer quarantine before deletion when the content is not plainly regenerable.
- Prefer copy, hash-verify, then delete over one-step moves of large data.
- Prefer leaving data where it is when a move has no named benefit.
- Prefer placeholders in reusable materials. Do not include personal paths, drive layouts, account IDs, or local package inventories unless the user asks for a local audit.

## Risk Classes

### Safe Clean

Usually safe after closing related apps:

- `%TEMP%` files older than a chosen threshold.
- `C:\Windows\Temp` files older than a chosen threshold.
- Recycle Bin, when the user agrees.
- Electron updater leftovers such as `*-updater\pending` and stale installers.
- Browser `Cache`, `Code Cache`, and `GPUCache`.
- Package-manager caches after package-manager state is healthy.
- NVIDIA/DirectX shader caches, with the warning that games may recompile shaders.

### Official-Tool Clean

Use built-in or vendor tools:

- WinSxS: DISM `AnalyzeComponentStore` and `StartComponentCleanup`.
- Windows Update and Delivery Optimization: Windows Settings or Disk Cleanup.
- Hibernation file: `powercfg /a` then `powercfg /h off` only if hibernation/Fast Startup is not needed.
- Store/UWP apps: Windows Settings move/uninstall.
- Visual Studio packages/workloads: Visual Studio Installer.
- Adobe/Office/MSI repair chains: vendor cleaner, repair, uninstall, or reinstall.

### Migrate or Configure

Move by supported configuration first:

- Downloads directory.
- Browser download directory.
- Scoop root/cache.
- winget portable root and default download directory.
- npm/pnpm/pip/uv/NuGet/Rust/Bun/HuggingFace/Torch/Playwright/Puppeteer caches.
- Game libraries through each launcher's move or locate feature (Steam, Epic, EA, Ubisoft, Xbox).
- AI model directories through app settings or environment variables.

### Investigate First

Do not delete until classified:

- `AppData\Roaming` app data.
- Browser `IndexedDB`, extension data, and profile roots.
- Chat app directories and downloads.
- `ProgramData` service databases.
- Indexer databases.
- Installer caches that appear orphaned.
- Folders that use hard links (freed space and copy size differ from the shown size).
- Game install folders shared by more than one library entry.

### Do Not Touch Manually

Do not manually delete or junction:

- `C:\Windows\Installer`
- `C:\Windows\WinSxS`
- `C:\Program Files\WindowsApps`
- Whole `%USERPROFILE%`
- Whole `AppData`
- Whole `ProgramData`
- Security software directories
- Driver stores and active driver service directories
- Password stores, authentication state, and device-bound app databases
- Protected Store/Xbox game install folders (use the app's Move instead)

## Junction Rule

Use junctions only when all are true:

1. The source is a cache or generated artifact.
2. The app is closed.
3. The target drive is stable and always mounted.
4. A backup or rename of the original directory is kept.
5. A rollback command is documented.
6. The app is tested immediately after the move.

Avoid junctions for chat apps, browser profile roots, app identities, databases, and system directories.

## Data Move Rule

Move large data only when all are true:

1. The benefit is named: performance, space, or consolidation.
2. The owning app or launcher is closed, or its own move feature is used.
3. The copy is verified by hash with zero differences before the source is deleted.
4. A deletion larger than the Recycle Bin is confirmed by the user as permanent.
5. Every reference to the old path is updated: environment variables, PATH, junctions, shortcuts, launcher records, uninstall entries.
6. The app is tested at the new location.

## Partition Rule

Change partitions only when all are true:

1. Physical order allows it: extensions take adjacent space on the right; shrinks come from the end.
2. The target size is above the supported minimum with margin.
3. Data on affected partitions is backed up and hash-verified.
4. Any script checks disk model, disk number, partition count, and partition number, and aborts on a mismatch.
5. The user has seen the alternatives, including a professional partition tool.
