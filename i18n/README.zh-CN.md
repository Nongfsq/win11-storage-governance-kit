<div align="center">

# Win11 存储治理

**一个 agent skill：先帮你清出 C 盘空间，再决定这些东西该放在电脑的哪块盘上。**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](../skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](../LICENSE)

[English](../README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md)

</div>

## 开始使用

把下面这段话粘贴给任何能读网页的 AI agent（Claude Code、Codex、Cursor 等都可以）：

```text
阅读 https://github.com/Nongfsq/win11-storage-governance-kit ，按 skills/win11-storage-governance/SKILL.md 操作。
帮我规划这台 Windows 11 的存储：清理 C 盘，并决定搬出来的数据放到其他哪块盘。
检查或改动这台电脑上的任何东西之前，先问我。
```

想以后一直能用，就装成 skill：

```text
把 https://github.com/Nongfsq/win11-storage-governance-kit 里的 skills/win11-storage-governance 文件夹
作为 agent skill 安装到你的 skills 目录，装好后告诉我。
```

## 它能做什么

- **先看整台机器。** 硬盘、分区、空闲空间、谁在占地方都弄清楚，搬过去的东西才放得对。
- **按你的硬件调整。** 一块 SSD 还是好几块盘，有没有 Dev Drive，都有对应方案。
- **只搬值得搬的，** 而且先复制、再校验、最后才删。
- **知道哪里有坑：** Windows 系统目录、游戏启动器、悄悄指向旧路径的缓存设置。

## 安全

你没开口之前，它只出方案。它从不手动动 Windows 系统目录，副本没校验通过之前也绝不删除。

## 支持

如果这个项目帮到了你，可以[请我喝杯咖啡](https://buymeacoffee.com/frankmenger)。

## 许可证

[MIT](../LICENSE)
