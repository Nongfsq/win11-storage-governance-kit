<div align="center">

# Win11 儲存空間治理

**一個 agent skill：先幫你清出 C 槽空間，再決定這些東西該放在電腦的哪顆硬碟上。**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](../skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](../LICENSE)

[English](../README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md)

</div>

## 開始使用

把下面這段話貼給任何能讀網頁的 AI agent（Claude Code、Codex、Cursor 等都可以）：

```text
閱讀 https://github.com/Nongfsq/win11-storage-governance-kit ，依照 skills/win11-storage-governance/SKILL.md 操作。
幫我規劃這台 Windows 11 的儲存空間：清理 C 槽，並決定搬出來的資料要放到哪一顆硬碟。
檢查或更動這台電腦上的任何東西之前，先問我。
```

想以後一直能用，就安裝成 skill：

```text
把 https://github.com/Nongfsq/win11-storage-governance-kit 裡的 skills/win11-storage-governance 資料夾
當作 agent skill 安裝到你的 skills 目錄，裝好後告訴我。
```

## 它能做什麼

- **先看整台電腦。** 硬碟、磁碟分割、可用空間、誰在佔空間都弄清楚，搬過去的東西才放得對。
- **依你的硬體調整。** 一顆 SSD 還是好幾顆硬碟，有沒有 Dev Drive，都有對應方案。
- **只搬值得搬的，** 而且先複製、再驗證、最後才刪除。
- **知道哪裡有陷阱：** Windows 系統資料夾、遊戲啟動器、悄悄指向舊路徑的快取設定。

## 安全

在你開口之前，它只提供方案。它從不手動動 Windows 系統資料夾，副本驗證通過之前也絕不刪除。

## 支持

如果這個專案幫到了你，可以[請我喝杯咖啡](https://buymeacoffee.com/frankmenger)。

## 授權

[MIT](../LICENSE)
