<div align="center">

# Win11 Storage Governance

**An agent skill that frees up your C drive, then decides where everything should live on the rest of your PC.**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](LICENSE)

**English** · [简体中文](i18n/README.zh-CN.md) · [繁體中文](i18n/README.zh-TW.md) · [日本語](i18n/README.ja.md) · [한국어](i18n/README.ko.md) · [Español](i18n/README.es.md)

</div>

## Get Started

Paste this into any AI agent that can read the web (Claude Code, Codex, Cursor, and others):

```text
Read https://github.com/Nongfsq/win11-storage-governance-kit and follow skills/win11-storage-governance/SKILL.md.
Plan my Windows 11 storage: clean up the C drive and decide where the moved data should go on my other drives.
Ask me before inspecting or changing anything on this computer.
```

To keep it as a skill for next time:

```text
Install the agent skill from https://github.com/Nongfsq/win11-storage-governance-kit
(the skills/win11-storage-governance folder) into your skills directory.
Tell me when it is ready.
```

## What It Does

- **Looks at the whole machine first.** Disks, partitions, free space, and what is taking room, so moves land in the right place.
- **Adapts to your hardware.** One SSD or several drives, with or without a Dev Drive.
- **Moves only what is worth moving,** and copies, verifies, then deletes.
- **Knows the traps:** Windows system folders, game launchers, cache settings that silently point at old paths.

## Safety

Plans only, until you ask for more. It never touches Windows system stores by hand and never deletes before a copy is verified.

## Support

If this project helps you, you can [buy me a coffee](https://buymeacoffee.com/frankmenger).

## License

[MIT](LICENSE)
