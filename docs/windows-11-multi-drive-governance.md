# Windows 11 Storage Governance Kit：整机存储治理

> 目标：清 C 盘只是入口。从 C 盘搬出去的东西总要落到别的盘，所以一开始就要看清整台机器：有几块盘、各自适合放什么、搬哪些值得、怎么搬才不丢数据、搬完哪些指向会失效。  
> 适用对象：有两块以上硬盘（或一块盘多个分区）的 Win11 设备，尤其是开发、游戏、AI 混用的工作站。  
> 姊妹篇：[C 盘治理与迁移方案](windows-11-c-drive-governance.md)。
>
> 这是给人看的可选读物；agent 以 `skills/win11-storage-governance/` 下的 SKILL.md 和 references 为准，两者不一致时以 references 为准。

## 隐私与模板化声明

文中所有盘符都是角色占位符（`<ToolsDrive>`、`<DevDrive>`、`<GamesDrive>` 等），不代表任何真实设备。用于具体机器时，先按第 1 节摸清硬件，再把角色对应到实际盘符。

除非用户明确要求检查本机，基于本文的 agent 只输出计划和模板，不读取本机的磁盘、注册表、环境变量或启动器记录。

---

## 0. 为什么要先看全局

只盯着 C 盘，常见的结果是：

- 缓存搬到了另一个分区，但两个分区在同一块物理盘上，速度没有任何变化；
- 开发工具装进了 Dev Drive，Defender 扫描变宽松，反而不合适；
- 想合并两个分区，删掉一个之后才发现空间被夹在中间，谁也吸收不了；
- 游戏搬完，启动器、卸载项、快捷方式还指向旧路径；
- 只改了 `HF_HOME`，更具体的旧变量还指向旧盘，工具悄悄在旧位置重建缓存。

先看全局，这些坑在规划阶段就能避开。

## 1. 第一步：摸清整机

| 要知道的 | 为什么 | 只读来源 |
|---|---|---|
| 物理盘、介质（NVMe / SATA SSD / HDD）、容量 | 同盘分区之间搬没有提速；慢盘适合老游戏和归档 | `Get-PhysicalDisk` |
| 每块盘上的分区顺序 | Windows 只能向右侧相邻空间扩展 | `Get-Partition`、磁盘管理 |
| 文件系统、空闲空间 | Dev Drive 是 ReFS；慢盘要留余量 | `Get-Volume` |
| 是否支持 / 已有 Dev Drive | 决定源码和缓存放哪 | 设置 > 系统 > 存储 > 磁盘和卷 |
| 大头数据归谁 | 游戏、模型、虚拟机、视频常比 C 盘垃圾大得多 | WizTree、TreeSize、启动器存储页 |
| 有多少东西引用了某个盘符 | 决定换盘符或合并的代价 | 见第 5 节 |

```powershell
Get-PhysicalDisk | Select-Object DeviceId, FriendlyName, MediaType, BusType, Size
Get-Partition | Sort-Object DiskNumber, Offset | Select-Object DiskNumber, PartitionNumber, DriveLetter, Offset, Size, Type
Get-Volume | Select-Object DriveLetter, FileSystemType, Size, SizeRemaining
```

不要把磁盘序列号、带人名的卷标写进可复用的文档。

## 2. 按硬件选布局（自适应）

| 硬件 | 建议 |
|---|---|
| 一块 SSD、一个分区 | 全放 C。用文件夹分层（工具目录、缓存根目录）加清理来治理，不靠搬家。经常编译代码、空间够时，可以考虑 Dev Drive 的 VHD。 |
| 一块 SSD、多个分区 | 把分区当文件夹看待，搬来搬去不提速。只有相邻、引用少时才考虑合并。 |
| SSD + HDD（或 SATA SSD） | 快盘：系统、工具、开发缓存、当前在玩的大游戏。慢盘：下载、归档、备份、老游戏和轻量游戏、不常读的模型。 |
| 多块 NVMe | 按角色分：系统 + 工具；Dev Drive 放源码和缓存；游戏 / 大数据一块盘。每块盘都留余量。 |
| 有 Dev Drive | 源码、包缓存、构建产物放 Dev Drive；工具、SDK、引擎留在 NTFS。 |
| 没有 Dev Drive | 源码和缓存放最快的非系统 NTFS 盘。Dev Drive 是可选项，不是前提。 |

角色可以共用一块盘，但每个角色只有一个归宿，每个工具只有一个明确的位置。两种布局都合适时，把两种都摆出来，附推荐和各自的空间、速度、风险。

## 3. 先问「值不值得」

搬任何数据之前，先说清收益，只有三种：

1. **性能**：主要是大量小文件的开发负载（源码、包缓存、构建产物）搬到更快的介质或 Dev Drive。
2. **空间**：源盘不够用，目标盘有余量。
3. **统一管理**：一类数据只有一个家。这本身是合理目标，但要说明它是为了整齐、不是为了速度，让用户自己权衡。

说不出收益就不搬。特别是浏览器、编辑器、聊天软件、网盘客户端的缓存：搬了没有提升，还多一条会失效的链接，原地清理即可。

## 4. Dev Drive 放什么

- 放：源码、包缓存、构建产物和中间文件。
- 不放：开发工具、SDK、编译器、引擎、IDE。微软的建议如此，因为受信任的 Dev Drive 上 Defender 运行在性能模式，扫描比较宽松，装在上面又被执行的程序应该放在普通 NTFS 卷。
- 创建 Dev Drive 需要未分配空间或 VHD 文件，以及管理员权限；先确认系统版本支持。

## 5. 分区合并和收缩：先看物理顺序

Windows 自带工具（磁盘管理、`diskpart`、`Resize-Partition`）只能：

- **扩展**：吃掉紧挨在右边的未分配空间；
- **收缩**：从分区末尾收缩。

所以：

- 两个分区之间隔着别的分区，就无法直接合并。删掉一个，它的空间会孤立在原处。
- C 盘收缩出来的空间通常落在 C 和恢复分区之间，后面的数据盘用不上。
- 位于磁盘末尾的分区，右边没有空间，想变大只能重建。

规划目标大小前（需要管理员 PowerShell）：

```powershell
Get-Partition -DiskNumber <n> | Sort-Object Offset | Select-Object PartitionNumber, DriveLetter, Offset, Size
Get-PartitionSupportedSize -DriveLetter <Letter>
```

`SizeMin` 常被不可移动的文件卡住，例如 NTFS 变更日志 `$UsnJrnl`、页面文件、休眠文件、卷影副本。目标大小要高于下限并留出余量。

**一开始就把三种方案都摆出来**，不要等用户问：

| 方案 | 速度 | 风险 |
|---|---|---|
| Windows 自带工具（只适用于相邻空间） | 快 | 低，但布局不允许时做不了 |
| 能挪动分区的专业分区工具（商业软件或可启动的 live 介质） | 大分区要数小时 | 中：中途断电可能损坏分区，先备份 |
| 复制出去 → 删除重建分区 → 复制回来 | 两次完整复制 | 数据风险低（前提是哈希校验），需要临时空间 |

**换盘符或合并前，先算迁移成本**：统计有多少用户 / 系统环境变量、PATH 项、计划任务、服务、配置文件、快捷方式、启动器库记录、junction 引用了这个盘符。引用很多时，代价往往大于收益。只读统计命令见 `skills/win11-storage-governance/references/drive-roles-and-moves.md`。

## 6. 缓存与环境变量：搬完之后最容易坏的地方

### 6.1 顺序

先备份现有变量 → 用官方设置或环境变量指到新位置 → 搬内容或让工具重建 → 删除旧目录（不留两份）→ 用工具自己的命令核对。

### 6.2 更具体的变量优先

很多工具既读一个总的根变量，又读更具体的变量，后者优先。例如 Hugging Face：`HF_HUB_CACHE`、旧的 `HUGGINGFACE_HUB_CACHE`、已弃用的 `TRANSFORMERS_CACHE` 会覆盖 `HF_HOME` 推出来的位置。只改 `HF_HOME` 时，要把这些具体变量一起清掉或改掉，否则工具会在旧盘悄悄重建目录。

### 6.3 老 junction 会失效

以前为了把缓存挪出 C 盘建的 junction（如 `~\.cache\*`、`%LOCALAPPDATA%\<工具>`），缓存再次搬家后还指向旧位置。要和环境变量一起改指新位置，或在工具已改用变量后删掉。

### 6.4 以工具自报的位置为准

```powershell
npm config get cache
pnpm store path
pnpm config get cache-dir
uv cache dir
pip cache dir
```

### 6.5 PATH

- 同一个命令在 PATH 里只能找到一份（`Get-Command <name> -All` 查重复）。装新版本前先卸旧版本。
- 系统 PATH 放 Windows 自带和所有账号都要用的工具；用户 PATH 放开发工具。
- 不留失效项和重复项。改之前把旧值备份成 JSON。
- 安装器和包管理器可能在安装或更新时自己改变量和 PATH。装完、更新完要复查；反复发生就写成自动修复。

## 7. 安全搬迁：复制 → 校验 → 删除

1. 关闭相关软件或启动器。
2. 复制到目标（robocopy 加 `/XJ`，不跟随 junction）。
3. 逐文件哈希校验，**0 差异**（例如 `rclone check <源> <目标> --one-way`）。
4. 再删源。

不用「移动」命令一步到位：中途失败会留下两份残缺数据。大目录校验「瞬间完成」，说明根本没有算哈希。

删除时：

- 优先进回收站。超过该盘回收站容量的删除是**永久删除**，必须事先说明并得到确认。
- 不是明显可再生的数据，先移到隔离区观察一段时间。
- 每次卸载或删除前，在自己的变更日志里记一行：删了什么、在哪、为什么、怎么恢复。

还要注意：

- **硬链接**：有些软件升级时用硬链接复用旧文件。删掉一个目录腾出的空间可能远小于显示的大小；普通复制会把硬链接的文件复制成多份，副本可能比原来大得多。用 `fsutil hardlink list <文件>` 检查，优先在软件里改存储位置。
- **注册表**：改之前先 `reg export` 到固定的备份目录。
- **动分区的脚本必须带护栏**：先核对磁盘型号、磁盘号、分区数量、分区号，再确认数据副本已校验；任何一项不符就中止，一个分区都不碰；默认只演练（dry run），显式加参数才执行。模板见 `references/verified-migration.md`。
- **WOF 压缩会丢**：用 CompactGUI 或 `compact /exe` 压缩过的文件，复制后会变回未压缩，目标盘要按未压缩大小留空间。到目标位置重新压缩：`compact /c /s /i /exe:xpress8k "<目标>\*"`。压缩率接近 1.0 的不值得压。

## 8. 游戏与启动器

### 8.1 动之前先查

- **共用安装目录**：有些产品共用同一个安装目录（例如本体和单独列出的在线模式或版本）。卸载其中一个可能删掉共用目录。
- **账号归属**：启动器只能校验当前登录账号拥有（或共享给它）的游戏。先记下每个游戏属于哪个账号。
- **校验瞬间完成 = 没校验**。

### 8.2 优先用启动器自己的功能

| 启动器 | 官方做法（以当前版本为准） |
|---|---|
| Steam | 设置 > 存储：添加库文件夹，在库之间移动游戏 |
| Xbox 应用 / 微软商店游戏 | 游戏的管理页面里「移动」。不要手动复制受保护的安装目录 |
| Ubisoft Connect | 「定位已安装的游戏」，指向现有目录 |
| EA app | 有「定位」或「移动」功能时用它 |
| Epic Games Launcher | 安装到现有目录，让它校验 |

### 8.3 手动搬（启动器不支持或需要批量校验时）

- **Steam**：关闭 Steam → 复制 `steamapps\common\<installdir>` 和对应的 `steamapps\appmanifest_<appid>.acf` 到目标库 → 校验后删源 → 启动 Steam，它会重新索引 `libraryfolders.vdf`。「应用和功能」里 `Steam App <appid>` 的 `InstallLocation` 可能不会自动更新，备份后手动改。
- **Ubisoft Connect**：安装位置记在启动器 `Installs\<id>` 键的 `InstallDir` 和卸载项的 `InstallLocation`。备份后改这两处，启动器就能直接认到新位置，不用重新下载。认到之后可能马上开始真正的游戏更新，目标盘要留空间。
- **EA、Epic、Xbox 等**：各有自己的安装记录。除非启动器有文档说明，不要手改记录，搬完用它的定位或校验功能。

### 8.4 搬完扫一遍

找出指向不存在路径的条目：桌面和开始菜单快捷方式、各启动器的库记录、Windows 卸载项、指向旧位置的 junction、Mod 管理器和叠加层的路径设置。

### 8.5 放哪里

当前在玩、吃性能的游戏放 NVMe；老游戏和轻量游戏放 SATA SSD 或 HDD，并留至少约 10% 空闲。

## 9. Windows 操作坑

- **管理员控制台的「选择」模式**：在管理员 PowerShell 窗口里点一下，会进入文本选择，标题出现「Select」，正在跑的脚本随之暂停。弹 UAC 前提醒用户别点窗口内容；脚本像是卡住时，先看窗口标题。
- **路径里有撇号**：用 `pwsh -Command '...'` 拼字符串会出错。写成 `.ps1` 文件，路径用 `-LiteralPath` 传。
- **MSIX 打包应用里 `%APPDATA%` 被重定向**：在打包应用（包括一些 AI 桌面客户端）内写 `%APPDATA%`，可能落进该包私有的 `LocalCache` 目录，外面看不到。共享的配置文件要在打包应用之外的普通终端里改。

## 10. 没覆盖到的软件：先搜索，再核实，再记录

kit 只列了常见工具和启动器。遇到别的，或者版本可能改变了行为时：

1. 先找厂商支持的方式：设置页、「移动」或「定位」功能、文档里的环境变量或配置项。
2. 以当前的官方文档和发布说明为准，记下资料对应的日期和版本。
3. 在本机用工具自己的报告核实（改前改后各看一次）。
4. 没有官方方式时，回到安全模型：先分类，再「复制 → 校验 → 删除」，或者只在满足 junction 条件时用 junction。
5. 说清楚哪些来自资料、哪些在本机验证过。

每次整理完，把这台机器的具体事实（盘符、角色分配、改过的引用）记在用户自己的设备档案或变更日志里，不放进公开仓库；可复用的发现匿名化后，经用户同意可以提 PR 补进本 kit。

## 11. 给 AI agent 的沟通规则

- 用户说「wait」「停」就立即停下，不再做任何改动，先问清楚。
- 用户问「为什么」时，如实说明这是按规则做的，还是确实有收益；不要为已经提出的方案找理由。
- 给多个选项时附上推荐，并说明各自的空间、速度和风险；专业工具方案一开始就摆出来。
- 跟随用户的语言；命令、路径和代码保持原样。
- 长时间操作先估算耗时；大段清单写进文件，不刷屏。

## 12. 定期检查

每月，或者大装大卸、加盘换盘之后，做一次只读检查：

- 指向不存在路径的环境变量、PATH 项、junction；
- 重复的命令（同一个工具有两份）；
- 各盘空闲空间是否低于余量；
- 启动器记录和卸载项是否指向不存在的目录。

## 13. 官方 / 权威参考

- Dev Drive：https://learn.microsoft.com/windows/dev-drive/
- 扩展基本卷：https://learn.microsoft.com/windows-server/storage/disk-management/extend-a-basic-volume
- 收缩基本卷：https://learn.microsoft.com/windows-server/storage/disk-management/shrink-a-basic-volume
- `compact` 命令：https://learn.microsoft.com/windows-server/administration/windows-commands/compact
- `rclone check`：https://rclone.org/commands/rclone_check/
- Hugging Face 环境变量：https://huggingface.co/docs/huggingface_hub/package_reference/environment_variables
