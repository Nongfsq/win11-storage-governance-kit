# Windows 11 Storage Governance Kit

中文 | [English](README.md)

一套 Windows 11 存储治理的 Codex Skills 工具包：从 C 盘臃肿入手，一路管到整台机器。

这个项目把一套真实可执行的 Win11 存储治理方法整理成可复用的 agent skill 和参考文档。它的核心不是简单“删垃圾”，而是治理存储：先识别和分类，再清理低风险缓存，把会反复膨胀的大型缓存迁出 C 盘，决定每类数据该放在哪块盘，带校验地搬过去，并用包管理器、环境变量、官方工具和自动化策略长期控制增长。

## 它解决什么问题

Windows 11 机器经常在这些位置堆出几十 GB 甚至上百 GB：

- `%TEMP%`、`C:\Windows\Temp`、更新缓存、Delivery Optimization。
- `AppData\Local` 和 `AppData\Roaming`。
- Electron updater 残留和浏览器 Profile 缓存。
- `C:\Windows\Installer`、WinSxS、WindowsApps 等系统管理目录。
- winget、Scoop、npm、pip、NuGet、Rust、Playwright、Puppeteer、Hugging Face、Torch 缓存。
- NVIDIA/DirectX shader cache、游戏启动器、AI 模型、开发 SDK。

普通清理教程通常只告诉你删几个缓存目录。但如果没有长期的存储策略，这些内容很快会重新长回来。

这个工具包提供的就是这套策略。

## 从 C 盘到整机

清 C 盘，就是把数据推到别的地方。如果只盯着 C 盘，很容易把缓存搬到同一块物理盘的另一个分区（没有提速）、把 SDK 装进 Dev Drive、合并分区时把空间孤立在中间，或者让启动器和环境变量继续指向旧路径。所以 skill 先看清整台机器，再按机器的情况调整方案：

- **先摸底。** 物理盘、介质、分区顺序、空闲空间、是否支持 Dev Drive、大头数据归谁。
- **自适应布局。** 单 SSD、SSD + HDD、多块 NVMe、有或没有 Dev Drive 各有对应方案。盘符角色（`<ToolsDrive>`、`<DevDrive>`、`<GamesDrive>`……）按设备实际情况对应。
- **先问值不值得。** 每次搬迁都要说清收益：性能、空间，还是统一管理。
- **带校验的搬迁。** 复制 → 哈希校验 0 差异 → 再删源；动分区的脚本自带护栏，默认只演练。
- **游戏与启动器。** Steam、Epic、EA、Ubisoft Connect、Xbox 的库迁移，共用安装目录、账号归属、失效记录。
- **缓存卫生。** 更具体的环境变量会覆盖通用变量，老 junction 会失效，同一个工具在 PATH 里只留一份。
- **搜索与学习。** 遇到 kit 没覆盖的工具，agent 先查当前官方文档，在本机核实，再把匿名化的结论记下来。

## 核心原则

- **先观察，再删除。** 先找出真实的大目录。
- **按风险分类。** 缓存、应用数据、安装器缓存、系统服务目录、用户文件不能用同一种删除策略。
- **优先使用官方工具。** WinSxS、Windows Update、Store/UWP、Visual Studio、驱动、MSI 修复都不应该靠手动删文件处理。
- **迁移会复发的大头。** 开发缓存、包缓存、下载、模型、游戏库、shader cache 应该有明确的非 C 盘归宿。
- **不要整体迁移系统状态。** 不要 junction `C:\Windows\Installer`、`C:\Windows\WinSxS`、`C:\Program Files\WindowsApps`、整个用户目录、整个 `AppData` 或整个 `ProgramData`。
- **有理由才搬，搬了要校验。** 先说清收益；复制、哈希校验，再删源。
- **保护隐私。** skill 默认只输出模板化计划，不读取本机用户目录、注册表、环境变量、日志或包清单，除非用户明确要求本机检查。

## 仓库结构

```text
.
├── docs/
│   ├── windows-11-c-drive-governance.md
│   ├── windows-11-multi-drive-governance.md
│   ├── agents/project-profile.md
│   ├── compatibility.md
│   ├── trigger-tuning.md
│   └── ...
├── examples/
│   ├── dry-runs.md
│   ├── usage-benchmark.md
│   └── replay-log-template.md
├── scripts/
│   ├── install.ps1
│   └── validate-pack.py
├── skills/
│   └── win11-storage-governance/
│       ├── SKILL.md
│       ├── agents/openai.yaml
│       └── references/
├── README.md
├── README.zh-CN.md
├── skill-pack.json
└── VERSION
```

## Skill

Skill 名称：

```text
win11-storage-governance
```

适合这些场景：

- Win11 C 盘空间异常膨胀。
- 分析 `AppData`、`C:\Windows\Installer`、WinSxS、WindowsApps。
- 判断 winget 和 Scoop 的分工。
- 迁移包管理器、开发工具、AI、浏览器、shader cache。
- 制作定期清理策略。
- 规划多块盘的职责，判断 Dev Drive 值不值得用。
- 合并、收缩、扩展分区，或者撤掉一个盘符。
- 在不同盘和启动器库之间搬游戏。
- 搬家之后缓存还落在旧盘的问题。
- 为单台 Win11 设备或一批类似设备制作安全方案。

Skill 本体保持简短，详细规则放在 `skills/win11-storage-governance/references/`：

- `adaptive-planning.md`：整机摸底、按硬件选布局、搜索与学习。
- `safety-model.md`：删除、迁移、分区的红线和风险分级。
- `runbook.md`：从定范围到自动化的分阶段流程。
- `drive-roles-and-moves.md`：盘符角色、值不值得搬、Dev Drive 范围、分区可行性、迁移成本。
- `verified-migration.md`：复制-校验-删除、带护栏的脚本、注册表备份、硬链接、WOF 压缩、Windows 操作坑。
- `game-libraries.md`：启动器迁移、共用安装目录、账号归属、搬完后的检查。
- `cache-and-env-hygiene.md`：缓存变量、junction、PATH、以工具自报为准。
- `agent-conduct.md`：何时停下、如实说明理由、怎样给选项。
- `device-profile-template.md`：给其他设备用的档案模板。

中文长文：`docs/windows-11-c-drive-governance.md`（C 盘）和 `docs/windows-11-multi-drive-governance.md`（整机）。

## 安装 Codex Skill

在仓库根目录运行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1
```

安装到指定 skills 目录：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1 -DestinationRoot "C:\Users\<User>\.codex\skills"
```

覆盖已有版本：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Force
```

## 示例 Prompt

```text
Use $win11-storage-governance to create a safe Windows 11 C-drive cleanup and storage migration plan for a developer workstation. Do not inspect the local machine.
```

整机规划：

```text
Use $win11-storage-governance to plan where data should live on a Windows 11 PC with two NVMe disks and a SATA SSD, used for games and code. Do not inspect the local machine.
```

如果要做本机检查，必须明确说：

```text
Use $win11-storage-governance to inspect this Windows 11 machine and report what is safe to clean. Do not delete anything.
```

## 验证

验证项目，并确认 validator 仍能发现已知问题：

```powershell
python .\scripts\validate-pack.py --self-test
python .\scripts\validate-pack.py .
```

validator 会检查：必需文件是否齐全、每个 reference 是否都在 `SKILL.md` 里有路由、`VERSION`、`skill-pack.json` 和 `CHANGELOG.md` 的版本是否一致、中英文 README 的章节是否对齐，以及有没有混入隐私信息或 `C:` 以外的具体盘符。验证在本地运行；仓库自带的 GitHub workflow 只在启用了 GitHub Actions 的地方跑同样的命令。

如果本机有 Codex 系统 skill validator，可以验证 skill：

```powershell
python C:\Users\<User>\.codex\skills\.system\skill-creator\scripts\quick_validate.py .\skills\win11-storage-governance
```

如果 Python 环境缺少 `PyYAML`，可以使用隔离运行方式：

```powershell
uvx --with pyyaml python C:\Users\<User>\.codex\skills\.system\skill-creator\scripts\quick_validate.py .\skills\win11-storage-governance
```

## 安全提示

这个项目默认保守。它不会建议手动删除 Windows 服务目录或安装器缓存，尤其是：

- 不要手动删除 `C:\Windows\Installer`。
- 不要手动删除 `C:\Windows\WinSxS`。
- 不要手动移动 `C:\Program Files\WindowsApps`。
- 不要整体 junction `AppData`、用户目录或 `ProgramData`。
- 副本没有通过哈希校验前，不要删源；超过回收站容量的删除是永久删除。
- 没确认分区相邻、收缩下限和备份之前，不要动分区。

高风险区域应使用官方工具、厂商卸载器、修复工具、隔离流程和回滚方案处理。

## 支持

如果这个项目对你有用，可以请我喝杯咖啡。

<a href="https://buymeacoffee.com/frankmenger"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy Me a Coffee" height="44"></a>

## 许可证

MIT License。
