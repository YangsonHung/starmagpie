<p align="center">
  <img src="docs/assets/app-icon.png" width="112" alt="StarMagpie 应用图标">
</p>

<h1 align="center">StarMagpie</h1>

<p align="center">在 Mac 上搜索、分类和回顾收藏的 GitHub 仓库。</p>
<p align="center"><a href="README.md">English</a> | <strong>简体中文</strong></p>
<p align="center"><a href="https://github.com/YangsonHung/starmagpie/releases/latest"><strong>下载 macOS 版</strong></a> | <a href="#安装">安装指南</a></p>

<p align="center">
  <a href="LICENSE"><img alt="GPL v3" src="https://img.shields.io/badge/License-GPLv3-blue.svg"></a>
  <a href="https://github.com/yangsonhung/starmagpie/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/yangsonhung/starmagpie/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-black.svg">
  <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-orange.svg">
  <img alt="CPUI" src="https://img.shields.io/badge/UI-CPUI-blue.svg">
  <img alt="SQLite" src="https://img.shields.io/badge/storage-SQLite-purple.svg">
</p>

StarMagpie 帮你按名称、主题或备注找回收藏的仓库。你可以使用自动分类，也可以手动指定分类，直接在应用里阅读 README。

应用采用 Rust 和 [CPUI](https://github.com/DEEIX-AI/cpui) 开发，直接连接 GitHub。仓库数据保存在本机 SQLite 中，令牌只保存在 macOS 钥匙串中。应用没有自建后端，也不收集远程统计数据。

![StarMagpie 使用示例数据展示仓库列表](docs/assets/library-zh.png)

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

**下载的是 DMG**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.dmg.sha256
```

**下载的是 ZIP**

```sh
cd ~/Downloads
shasum -a 256 -c StarMagpie-unsigned.zip.sha256
```

结果末尾显示 `OK` 后再安装。如果校验失败，请从同一发布页重新下载这两个文件。

### 安装与启动

1. 双击 DMG 打开磁盘映像，或双击 ZIP 解压。
2. 将 **StarMagpie.app** 拖入「应用程序」。如果使用 DMG，复制完成后推出磁盘映像。
3. 从「应用程序」打开 **StarMagpie**。

### macOS 阻止首次打开

如果 macOS 提示无法验证开发者，请先确认安装包来自本项目的 GitHub Releases，且校验已通过。确认信任该应用后，先尝试打开一次，再前往「系统设置 → 隐私与安全性」，点击「仍要打开」并确认。详见 [Apple 官方说明](https://support.apple.com/zh-cn/102445)。

### macOS 提示应用已损坏

如果 macOS 提示「StarMagpie.app 已损坏，无法打开」，请从 [GitHub Releases](https://github.com/YangsonHung/starmagpie/releases/latest) 重新下载安装包，并[校验 SHA-256](#下载与校验)。**如果校验失败或系统检测到恶意软件，请勿执行下方命令，也不要打开应用。**

确认安装包来源可信且校验通过后，将 **StarMagpie.app** 拖入「应用程序」。如果仍提示应用已损坏，可在「终端」执行以下命令，仅移除 StarMagpie 应用包及其内部文件的下载隔离标记。

```sh
xattr -dr com.apple.quarantine "/Applications/StarMagpie.app"
```

然后从「应用程序」重新打开 **StarMagpie**。

## 使用

1. 选择「打开本地仓库」离线使用，或登录 GitHub 同步 Stars。可以从「数据」菜单导入[示例归档](tests/archive-v1.json)，导入的记录会合并到当前库。
2. 在列表或卡片中浏览仓库。搜索范围包括名称、描述、编程语言、主题和备注，空格分隔的关键词需全部命中。可按分类和编程语言筛选，按星标数、加星时间、更新时间或名称升降序排序。
3. 点击仓库查看 README、修改备注和手动分类，更改即时保存。应用内置 13 种分类。「自动分类」恢复关键词匹配，「强制未分类」排除自动匹配。
4. 可复制链接、打开 GitHub，或确认「取消 Star」移除 GitHub 上的收藏。请求失败时保留本地记录。
5. 在应用菜单打开「设置…」或按 `⌘,`，登录前后均可切换应用语言和外观。支持英文、简体中文、浅色和深色，语言和外观均可跟随系统。侧栏开关固定在窗口控制按钮右侧，滑动时再次点击即可反向。开启 macOS「减少动态效果」后直接切换。

## 同步、归档和隐私

| 操作 | 对本地库的影响 |
| --- | --- |
| 导入 v1 JSON 归档 | 更新 GitHub 仓库 ID 相同的记录，包括备注、手动分类和最后查看时间。保留归档中没有的仓库。 |
| 导出 | 导出全部仓库，不受筛选条件影响。不含凭据和设置。请妥善保管归档。 |
| 完整同步 | 相同 ID 保留本地编辑。当前令牌可见的 Stars 列表中缺少的仓库会被移除。任一页请求或解码失败都不会合并。 |
| 确认退出登录 | 删除当前令牌和本地仓库，包括备注。保留语言和外观设置。 |

数据库位于 `~/Library/Application Support/StarMagpie-Rust/library.sqlite3`。README 由系统 WebKit 展示，页面脚本已禁用。头像和 README 图片请求不会携带 API 认证头。

### GitHub 令牌权限

StarMagpie 启动时会检查 macOS 钥匙串中保存的登录信息。若系统请求授权，请确认请求来自 StarMagpie。无法恢复登录时可手动输入令牌。

打开 [Classic Token 设置](https://github.com/settings/tokens/new)，设置有效期并按需勾选权限。同步公开仓库和取消 Star 可使用 `public_repo`。访问私有仓库需要权限更广的 `repo`。授权前请查看 [GitHub 权限说明](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/scopes-for-oauth-apps)。

将令牌粘贴到应用的安全输入框。「更新 GitHub Token」会先验证新令牌，再保存并同步。缩小权限可能移除不再可见的仓库和对应备注。请勿在 Issue 或截图中泄露令牌。

## 开发与打包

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

打包脚本按本机架构构建，将 `StarMagpie.app`、`StarMagpie-unsigned.dmg`、`StarMagpie-unsigned.zip` 及两个 SHA-256 校验文件写入 `dist/<Cargo 版本号>/`。本地构建时，在这个目录运行对应的 `shasum` 命令，然后按[安装指南](#安装)安装。

[发布工作流](.github/workflows/release-unsigned.yml)构建并校验安装包。推送与 Cargo 版本匹配的 `v<版本号>` 标签后，工作流会将产物发布到 GitHub Releases。交互式发布脚本和本地检查见[贡献指南](CONTRIBUTING.md)。

| 位置 | 内容 |
| --- | --- |
| [Cargo.toml](Cargo.toml)、[Cargo.lock](Cargo.lock) | 包元数据和依赖锁定版本 |
| [src/](src/) | 应用、CPUI 界面、GitHub 客户端、SQLite 存储及钥匙串集成 |
| [locales/](locales/) | 英文和简体中文 Fluent 语言文件 |
| [macos/](macos/) | 应用包元数据和图标资源 |
| [tests/](tests/) | Rust 测试使用的 v1 合成归档 |
| [docs/](docs/architecture.md) | 技术架构、README 渲染与[界面验收清单](docs/features/library.md) |

## 贡献与许可证

请阅读[贡献指南](CONTRIBUTING.md)、[行为准则](CODE_OF_CONDUCT.md)、[安全政策](SECURITY.md)和[支持范围](SUPPORT.md)。StarMagpie 使用 [GNU GPL v3.0](LICENSE) 许可证。
