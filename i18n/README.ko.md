<div align="center">

# Win11 저장 공간 관리

**C 드라이브 공간을 확보한 뒤, PC의 어느 드라이브에 무엇을 둘지까지 정해 주는 agent skill입니다.**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](../skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](../LICENSE)

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md)

</div>

## 시작하기

웹을 읽을 수 있는 AI 에이전트(Claude Code, Codex, Cursor 등)에 아래 문장을 그대로 붙여 넣으세요:

```text
https://github.com/Nongfsq/win11-storage-governance-kit 을 읽고 skills/win11-storage-governance/SKILL.md 를 따라 주세요.
이 Windows 11의 저장 공간을 계획해 주세요.
C 드라이브를 정리하고, 옮긴 데이터를 다른 어느 드라이브에 둘지 정해 주세요.
이 컴퓨터를 살펴보거나 바꾸기 전에는 반드시 먼저 물어봐 주세요.
```

다음에도 쓸 수 있도록 skill로 설치하려면:

```text
https://github.com/Nongfsq/win11-storage-governance-kit 의 skills/win11-storage-governance 폴더를
agent skill로 당신의 skills 디렉터리에 설치하고, 준비되면 알려 주세요.
```

## 하는 일

- **먼저 컴퓨터 전체를 봅니다.** 디스크, 파티션, 여유 공간, 무엇이 공간을 차지하는지 파악한 뒤 옮길 곳을 정합니다.
- **하드웨어에 맞춥니다.** SSD 한 개든 여러 드라이브든, Dev Drive가 있든 없든 맞는 방안이 있습니다.
- **옮길 가치가 있는 것만 옮기고,** 복사, 검증, 삭제 순서로 진행합니다.
- **함정을 알고 있습니다:** Windows 시스템 폴더, 게임 런처, 몰래 옛 경로를 가리키는 캐시 설정.

## 안전

요청하기 전까지는 계획만 세웁니다. Windows 시스템 영역을 손으로 건드리지 않으며, 복사본 검증이 끝나기 전에는 삭제하지 않습니다.

## 후원

이 프로젝트가 도움이 되었다면 [커피 한 잔](https://buymeacoffee.com/frankmenger) 사 주세요.

## 라이선스

[MIT](../LICENSE)
