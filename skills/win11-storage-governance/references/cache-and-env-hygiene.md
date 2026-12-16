# Cache and Environment Hygiene

Read this before relocating a cache, changing cache environment variables or PATH, or after any cache or tool has moved. Most breakage after a reorganization comes from stale pointers, not from the data itself.

## 1. Order of Operations

1. Back up the current values (section 5).
2. Set the new location through the tool's supported setting or environment variable.
3. Move or let the tool rebuild the content.
4. Remove the old directory. Do not keep two live copies.
5. Confirm with the tool's own report (section 4).

## 2. More Specific Variables Win

Many tools read a general root variable and also more specific ones that override it. Changing only the root leaves the specific ones pointing at the old place, and the tool silently rebuilds the old directory.

Example: Hugging Face reads `HF_HOME`, but `HF_HUB_CACHE`, the legacy `HUGGINGFACE_HUB_CACHE`, and the deprecated `TRANSFORMERS_CACHE` take precedence for their parts. When moving `HF_HOME`, remove or update those too.

Check for leftovers that point at missing paths:

```powershell
foreach ($scope in 'User', 'Machine') {
    [Environment]::GetEnvironmentVariables($scope).GetEnumerator() |
        Where-Object { "$($_.Value)" -match '^[A-Za-z]:\\' -and -not (Test-Path -LiteralPath "$($_.Value)") } |
        ForEach-Object { "$scope  $($_.Key) = $($_.Value)" }
}
```

## 3. Junctions Go Stale

Old junctions (for example under `~\.cache\` or `%LOCALAPPDATA%\<tool>`) keep pointing at the previous cache location after the cache moves. Update them together with the environment variables, or remove them when the tool now uses the variable.

```powershell
# Junctions and symlinks in a folder, with their targets and whether the target exists
Get-ChildItem -LiteralPath "$env:LOCALAPPDATA", "$HOME\.cache" -Force -ErrorAction SilentlyContinue |
    Where-Object { $_.LinkType } |
    Select-Object FullName, LinkType, @{ n = 'Target'; e = { $_.Target } }, @{ n = 'TargetExists'; e = { Test-Path -LiteralPath "$($_.Target)" } }
```

## 4. Trust the Tool's Own Report

Ask each tool where it actually writes, before and after the change:

```powershell
npm config get cache
pnpm store path
pnpm config get cache-dir
uv cache dir
pip cache dir
cargo --version; $env:CARGO_HOME
```

If a tool is not listed, find its documented command or setting (`adaptive-planning.md`, research) rather than guessing from folder names.

## 5. PATH and Variable Rules

- One copy of each command on PATH. Uninstall the old version before installing a new one; `Get-Command <name> -All` shows duplicates.
- Machine PATH: Windows directories and tools every account and service needs. User PATH: developer tools. Neither holds paths into another user's profile.
- No dead or duplicate PATH entries.
- Change PATH and variables with `[Environment]::SetEnvironmentVariable`, after saving the old values:

```powershell
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
@{ User = [Environment]::GetEnvironmentVariables('User'); Machine = [Environment]::GetEnvironmentVariables('Machine') } |
    ConvertTo-Json -Depth 3 | Set-Content -LiteralPath "<DataDrive>:\Backups\env\env-$stamp.json"
```

- Installers and package managers may rewrite variables or PATH during install or update (for example a package manifest that sets its own cache variables). After installs and updates, re-check the variables the plan relies on, and automate the repair if it recurs.

## 6. Leave App Caches Alone

Browser, editor, chat, and sync-client caches gain nothing from relocation and add links that break on app updates. Clean them in place; move only caches that are large, regenerable, and owned by a tool with a supported location setting.
