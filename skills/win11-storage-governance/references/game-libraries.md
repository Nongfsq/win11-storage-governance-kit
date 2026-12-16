# Game Libraries

Read this before uninstalling, moving, or re-linking games between drives or launcher libraries. Steps are generic; launcher behavior changes between versions, so confirm the current method in the launcher's own help (see `adaptive-planning.md`, research).

## 1. Check the Install Before Touching It

- **Shared install folders.** Some products share one install folder (for example a base game and a separately listed online mode or edition). Uninstalling one can delete the shared folder. Check whether another library entry points at the same folder before uninstalling.
- **Account ownership.** A launcher can only verify or repair games owned by, or shared to, the account currently signed in. Note which account owns each game before moving it.
- **Verification that finishes instantly did not verify.** A real integrity check reads the whole install and takes minutes on large games.
- **Record the install folder name, the manifest or record file, and the size** before the move, so the result can be compared.

## 2. Prefer the Launcher's Own Move

Most launchers can move or re-detect an install. Use that first:

| Launcher | Supported path (check current version) |
| --- | --- |
| Steam | Settings > Storage: add a library folder, then move the game between libraries |
| Xbox app / Microsoft Store games | The game's Manage page: Move. Never copy files out of the protected install folders by hand |
| Ubisoft Connect | Locate installed game, pointing at the existing folder |
| EA app | Locate or move feature for the game, when offered |
| Epic Games Launcher | Install to the existing folder, then let it verify |

Fall back to a manual copy only when the launcher's move is unavailable or the user wants a hash-verified copy (for example many games at once).

## 3. Manual Move Pattern

Follow `verified-migration.md` (copy, verify, then delete). Launcher-specific parts:

### Steam

1. Exit Steam completely.
2. Copy `steamapps\common\<installdir>` and its `steamapps\appmanifest_<appid>.acf` from the source library to the target library (the target must already be a Steam library folder).
3. Hash-verify, then delete the source copy.
4. Start Steam. It re-indexes `libraryfolders.vdf` and finds the game in the new library.
5. The Windows uninstall entry (`Steam App <appid>` under the Uninstall registry keys) may keep the old `InstallLocation`. Check it and update it after a `reg export` backup.

### Ubisoft Connect

The install location is kept in the registry under the launcher's `Installs\<id>` key (`InstallDir`) and in the game's uninstall entry (`InstallLocation`). After backing them up, updating both lets the launcher recognize the new location without re-downloading. It may then start a real game update right away; leave free space on the target.

### EA app, Epic Games Launcher, Xbox app, others

Each keeps its own install records (manifests, registry keys, or a database). Do not edit those records unless the launcher documents it; use its locate or verify feature after the move.

## 4. Sweep After Any Move

Look for entries that point at paths that no longer exist:

- Desktop and Start-menu shortcuts.
- Each launcher's library and install records.
- Windows uninstall entries (`InstallLocation`).
- Junctions and symbolic links that pointed into the old location.
- Mod managers, trainers, or overlays configured with the old path.

```powershell
# Uninstall entries whose InstallLocation no longer exists (read-only)
$keys = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*',
        'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
        'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'
Get-ItemProperty $keys -ErrorAction SilentlyContinue |
    Where-Object { $_.InstallLocation -and -not (Test-Path -LiteralPath $_.InstallLocation) } |
    Select-Object DisplayName, InstallLocation
```

## 5. Compression and Placement

- If the games were compressed with WOF (CompactGUI or `compact /exe`), the copy is uncompressed. Re-compress at the target and skip games whose ratio is close to 1.0 (`verified-migration.md`, section 6).
- Put demanding, current games on fast NVMe; old or light games fit a SATA SSD or HDD. Keep at least about 10% free on slow drives.
- Shader caches regenerate; they can be cleared but expect stutter while games recompile.
