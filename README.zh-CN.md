<p align="center">
  <img src="docs/assets/app-icon.png" width="96" alt="StarMagpie 应用图标">
</p>

<h1 align="center">StarMagpie</h1>

<p align="center">
  <a href="https://github.com/YangsonHung/starmagpie/releases/latest"><img src="https://img.shields.io/github/v/release/YangsonHung/starmagpie" alt="最新版本"></a>
  <a href="https://github.com/YangsonHung/starmagpie/actions/workflows/ci.yml"><img src="https://github.com/YangsonHung/starmagpie/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-blue.svg" alt="GPL v3"></a>
  <img src="https://img.shields.io/badge/macOS-14%2B-black.svg" alt="macOS 14+">
  <a href="https://github.com/rust-lang/rust"><img src="https://img.shields.io/badge/Rust-2024-orange.svg" alt="Rust 2024"></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img src="https://img.shields.io/badge/UI-CPUI-blue.svg" alt="CPUI"></a>
  <img src="https://img.shields.io/badge/storage-SQLite-purple.svg" alt="SQLite">
</p>

<p align="center">StarMagpie 是一款基于 <a href="https://github.com/DEEIX-AI/cpui">CPUI</a> 和 <a href="https://github.com/rust-lang/rust">Rust</a> 构建的 GitHub Stars 管理工具，适用于 macOS。</p>

<p align="center"><a href="README.md">English</a> | <strong>简体中文</strong></p>

<p align="center">
  <a href="https://github.com/YangsonHung/starmagpie/releases/latest"><strong>下载</strong></a> |
  <a href="#安装">安装指南</a> |
  <a href="#使用">使用指南</a> |
  <a href="CHANGELOG.md">更新日志</a>
</p>

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/assets/detail-zh.webp">
  <img width="100%" src="docs/assets/library-zh.webp" alt="StarMagpie 卡片视图、搜索结果，以及并排显示的仓库 README 和个人备注">
</picture>

## 主要功能

- **同步 GitHub Stars**，更新仓库信息时保留本地备注和手动分类。
- **按关键词自动分类**，内置 13 种分类，支持手动调整。
- **跨字段搜索**仓库名、描述、主题、编程语言和个人备注，还可按分类和语言筛选结果。
- **切换卡片和[列表视图](docs/assets/library-zh.png)**，两种视图均可按名称、星标数、加星时间或更新时间排序。
- **预览 README**，在[仓库详情](docs/assets/detail-zh.webp)中一边阅读文档，一边编辑备注。
- **离线浏览和搜索**已保存的仓库和备注，支持导入和导出 JSON 归档。

## 安装

需要 **macOS 14 或更高版本**。安装包使用临时签名（ad hoc），没有 Developer ID 签名，也未经 Apple 公证。

### 下载与校验

在[最新发布页](https://github.com/YangsonHung/starmagpie/releases/latest)确认芯片架构。`arm64` 适用于 Apple 芯片，`x86_64` 适用于 Intel 芯片，Universal 两者均支持。

从下表选择一种格式，下载同一行的安装包和 SHA-256 校验文件。

| 格式 | 安装包 | 配套校验文件 |
| --- | --- | --- |
| DMG（推荐） | [StarMagpie-unsigned.dmg](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.dmg) | [StarMagpie-unsigned.dmg.sha256](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.dmg.sha256) |
| ZIP | [StarMagpie-unsigned.zip](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.zip) | [StarMagpie-unsigned.zip.sha256](https://github.com/YangsonHung/starmagpie/releases/latest/download/StarMagpie-unsigned.zip.sha256) |

将两个文件放在「下载」文件夹，保留原文件名。在「终端」中执行对应的命令。

**DMG**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.dmg.sha256
```

**ZIP**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.zip.sha256
```

结果末尾显示 `OK` 后再安装。如果校验失败，请从同一发布页重新下载这两个文件。

### 安装与启动

1. 双击 DMG 打开磁盘映像，或双击 ZIP 解压。
2. 将 **StarMagpie.app** 拖入「应用程序」。如果使用 DMG，复制完成后推出磁盘映像。
3. 从「应用程序」打开 **StarMagpie**。

如果应用无法打开，请参阅[故障排查](#故障排查)。

## 使用

### 同步 GitHub Stars

StarMagpie 启动时会检查 macOS 钥匙串中保存的登录信息。若系统请求授权，请确认请求来自 StarMagpie。首次手动登录时，按以下步骤操作。

1. 打开 [GitHub Classic Token 设置](https://github.com/settings/tokens/new)，创建个人访问令牌并设置有效期。同步公开仓库和取消 Star 可使用 `public_repo`。访问私有仓库需要权限更广的 `repo`。授权前请查看 [GitHub 权限说明](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)。
2. 在「GitHub Token」输入框粘贴令牌，点击「连接 GitHub」。应用验证通过后会保存令牌并开始首次同步。
3. 在工具栏点击「同步」刷新仓库列表。选择「更新 GitHub Token」更换令牌后，应用会先验证新令牌，再重新同步。

**缩小令牌权限前，请先导出需要保留的记录。** 完整同步会删除新令牌无法访问的仓库在本机的记录和备注。

### 离线使用

选择「打开本地仓库」，无需登录即可浏览已保存的仓库。也可以下载[示例归档](tests/archive-v1.json)，通过「数据 → 导入仓库」将示例数据合并到当前库。预览 README 需要连接 GitHub。

### 管理仓库

- 按 `⌘F` 搜索。用空格分隔多个关键词，结果需要匹配全部关键词。例如，搜索 `rust sqlite` 可以找到使用 Rust 编写、备注中含有 SQLite 的仓库。
- 点击仓库即可编辑备注或修改分类，更改即时保存。选择「自动分类」恢复关键词匹配，选择「强制未分类」可让该仓库保持未分类状态。
- 在仓库详情中可以复制链接、打开 GitHub，或确认「取消 Star」来移除 GitHub 上的星标。请求失败时，本地记录会保留。

### 设置

在应用菜单中选择「设置…」或按 `⌘,`，登录前后均可使用。语言可选英文或简体中文，外观可选浅色或深色，两项均可跟随系统。

点击窗口控制按钮旁的开关可收起或展开侧栏。动画过程中再次点击可反向切换。开启 macOS「减少动态效果」后，侧栏会立即切换。

## 数据与隐私

StarMagpie 直接连接 GitHub，无需中转服务器，也不收集远程统计数据。令牌仅保存在 macOS 钥匙串中。SQLite 数据库位于 `~/Library/Application Support/StarMagpie-Rust/library.sqlite3`。

| 操作 | 对本地库的影响 |
| --- | --- |
| 同步 | 按 GitHub 仓库 ID 更新信息，保留备注、手动分类和最后查看时间。仅在所有分页均加载成功后，才会移除星标列表中已不存在的仓库。 |
| 导入 | 从 v1 JSON 归档添加新仓库，覆盖相同 ID 的全部字段，包括备注。保留归档中没有的仓库。 |
| 导出 | 导出全部仓库，不受筛选条件影响。不含令牌和设置。请妥善保管归档。 |
| 退出登录 | 删除应用保存的令牌和全部本地仓库记录，包括备注。保留语言和外观设置。 |

README 预览使用系统 WebKit，页面脚本已禁用。头像和 README 图片请求不会携带 GitHub API 认证头。

## 故障排查

### macOS 阻止首次打开

如果 macOS 提示无法验证开发者，请先确认安装包来自本项目的 GitHub Releases，且校验已通过。确认信任该应用后，先尝试打开一次，再前往「系统设置 → 隐私与安全性」，点击「仍要打开」并确认。详见 [Apple 官方说明](https://support.apple.com/zh-cn/102445)。

### macOS 提示应用已损坏

如果 macOS 提示「StarMagpie.app 已损坏，无法打开」，请从 [GitHub Releases](https://github.com/YangsonHung/starmagpie/releases/latest) 重新下载安装包，并[校验 SHA-256](#下载与校验)。**如果校验失败或系统检测到恶意软件，请勿执行下方命令，也不要打开应用。**

确认安装包来源可信且校验通过后，将 **StarMagpie.app** 拖入「应用程序」。如果仍提示应用已损坏，可在「终端」执行以下命令，仅移除 StarMagpie 应用包及其内部文件的下载隔离标记。

```sh
xattr -dr com.apple.quarantine "/Applications/StarMagpie.app"
```

然后从「应用程序」重新打开 **StarMagpie**。

## 开发

### 从源码运行

安装 [Rust 稳定版](https://rustup.rs/)、Cargo 和 Apple 命令行工具（`xcode-select --install`），在终端执行以下命令。

```sh
git clone https://github.com/YangsonHung/starmagpie.git
cd starmagpie
cargo run --locked
```

### 检查与打包

在仓库根目录执行以下命令。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
./scripts/package-unsigned.sh
```

打包脚本按本机架构构建，将 `StarMagpie.app`、`StarMagpie-unsigned.dmg`、`StarMagpie-unsigned.zip` 及两个 SHA-256 校验文件写入 `dist/<Cargo 版本号>/`。本地构建时，在这个目录运行对应的 `shasum` 命令，然后按[安装步骤](#安装与启动)操作。

[发布工作流](.github/workflows/release-unsigned.yml)构建并校验安装包。推送与 Cargo 版本匹配的 `v<版本号>` 标签后，工作流会将产物发布到 GitHub Releases。交互式发布脚本和本地检查见[贡献指南](CONTRIBUTING.md)。

### 项目结构

| 位置 | 内容 |
| --- | --- |
| [Cargo.toml](Cargo.toml)、[Cargo.lock](Cargo.lock) | 包元数据和依赖锁定版本 |
| [src/](src/) | 应用、CPUI 界面、GitHub 客户端、SQLite 存储及钥匙串集成 |
| [locales/](locales/) | 英文和简体中文 Fluent 语言文件 |
| [macos/](macos/) | 应用包元数据和图标资源 |
| [tests/](tests/) | Rust 测试使用的 v1 合成归档 |
| [docs/](docs/) | [技术架构](docs/architecture.md)、[README 渲染](docs/features/show-readme-in-detail.md)与[界面验收清单](docs/features/library.md) |

## 参与贡献

欢迎通过 [GitHub Issues](https://github.com/YangsonHung/starmagpie/issues) 报告问题、提出功能建议或咨询用法。详见[支持范围](SUPPORT.md)。

提交 Pull Request 前，请阅读[贡献指南](CONTRIBUTING.md)和[行为准则](CODE_OF_CONDUCT.md)。如发现安全漏洞，请按[安全政策](SECURITY.md)私下报告。请勿在 Issue、日志或截图中公开令牌或私有仓库数据。

## 许可证

StarMagpie 采用 [GNU 通用公共许可证第 3 版（GPLv3）](LICENSE)。
