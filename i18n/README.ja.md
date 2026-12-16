<div align="center">

# Win11 ストレージ管理

**C ドライブの空きを作り、そのあと PC のどのドライブに何を置くかまで決める agent skill です。**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](../skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](../LICENSE)

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md)

</div>

## はじめかた

Web を読める AI エージェント（Claude Code、Codex、Cursor など）に、次の文をそのまま貼り付けてください：

```text
https://github.com/Nongfsq/win11-storage-governance-kit を読み、skills/win11-storage-governance/SKILL.md に従ってください。
この Windows 11 のストレージを計画してください。
C ドライブを整理し、移したデータをほかのどのドライブに置くかを決めてください。
このパソコンを調べたり変更したりする前に、必ず私に確認してください。
```

次回からも使えるよう skill として入れておく場合：

```text
https://github.com/Nongfsq/win11-storage-governance-kit の skills/win11-storage-governance フォルダーを
agent skill としてあなたの skills ディレクトリにインストールし、準備ができたら教えてください。
```

## できること

- **まずマシン全体を見る。** ディスク、パーティション、空き容量、何が場所を取っているかを把握してから移動先を決めます。
- **ハードウェアに合わせる。** SSD 1 台でも複数ドライブでも、Dev Drive の有無にかかわらず対応します。
- **移す価値のあるものだけを移し、** コピー、検証、削除の順で進めます。
- **落とし穴を知っている：** Windows のシステムフォルダー、ゲームランチャー、古いパスを指したままのキャッシュ設定。

## 安全性

頼まれるまでは計画を出すだけです。Windows のシステム領域を手作業で触ることはなく、コピーの検証が済むまで削除しません。

## サポート

このプロジェクトが役に立ったら、[コーヒーをおごって](https://buymeacoffee.com/frankmenger)いただけるとうれしいです。

## ライセンス

[MIT](../LICENSE)
