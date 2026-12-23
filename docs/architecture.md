# StarMagpie 技术架构

StarMagpie 是一款用 Rust 2024 编写的 macOS 桌面应用。主窗口和设置窗口共享应用状态。GitHub 提供仓库元数据和 README，SQLite 保存仓库及本地编辑，macOS 钥匙串保存 GitHub 令牌。

## 模块

| 模块 | 职责 |
| --- | --- |
| [main.rs](../src/main.rs) | 加载 Fluent 语言资源，初始化数据库、GitHub 客户端和 CPUI 窗口 |
| [ui.rs](../src/ui.rs) | 协调会话、后台任务、文件选择、数据写入和界面刷新 |
| [auth.rs](../src/ui/auth.rs) | 登录、令牌替换和退出确认 |
| [settings.rs](../src/ui/settings.rs)、[macos.rs](../src/ui/macos.rs) | 设置窗口、应用菜单、外观、语言和原生窗口按钮布局 |
| [browser.rs](../src/ui/browser.rs) | 侧栏、筛选、虚拟表格、卡片、快捷操作与头像 |
| [detail.rs](../src/ui/detail.rs) | 双栏详情、分类、备注和 README 加载状态 |
| [library.rs](../src/library.rs) | 仓库模型、分类规则、筛选与排序 |
| [store.rs](../src/store.rs) | SQLite 事务、按 ID 合并和 JSON 归档 |
| [github.rs](../src/github.rs) | reqwest 请求、分页、响应解码和错误分类 |
| [credentials.rs](../src/credentials.rs) | macOS 钥匙串查询、写入和删除 |
| [readme.rs](../src/readme.rs)、[readme.css](../src/readme.css) | 通过 Wry 挂载 WKWebView，管理文档、样式与链接 |

## 启动与认证

应用首先查找服务名为 `com.yangsonhung.StarMagpie.rust`、账号为 `github-token` 的钥匙串条目。如果该条目不存在，每个本地库可尝试一次只读查询服务名为 `com.yangsonhung.StarMagpie` 的同名账号。检查标记在读取前写入 SQLite，记录是否已尝试，不包含凭据。只有 `GET /user` 验证通过后，才会保存候选令牌。访问被拒绝或验证失败时显示登录页。

手动登录和替换令牌成功后启动同步。首次复用登录时，空库自动同步，已有仓库的用户可以手动同步。退出登录删除应用自己的钥匙串条目和本地仓库，保留偏好与检查标记。

## 请求与状态

- 网络请求在后台线程执行。结果通过通道发回 UI，CPUI Waker 请求重绘。账号操作和仓库集合更新串行执行，头像与 README 独立加载。
- 同步调用 `GET /user/starred`，每页 100 条，使用 `sort=updated` 和 `Accept: application/vnd.github.star+json` 以接收 `starred_at`。某页失败时放弃整次同步结果。
- 详情按仓库 ID 定位。打开详情会记录最后查看时间。备注和手动分类立即保存，写入失败时保留编辑并可重试。
- 详情关闭、切换或仓库更名时丢弃原请求的接收端，避免迟到的响应覆盖其他仓库。渲染和链接策略见 [README 预览](features/show-readme-in-detail.md)。

## 本地数据

数据库路径为 `~/Library/Application Support/StarMagpie-Rust/library.sqlite3`。`repositories` 表以 GitHub 的 64 位整数 `id` 为主键，`record` 列保存仓库 JSON。`settings` 表保存语言、外观及登录检查标记。

| 操作 | 相同 ID | 输入中缺少的本地 ID |
| --- | --- | --- |
| 导入归档 | 按归档内容覆盖全部字段，重复 ID 以最后一条为准 | 保留 |
| 完整同步 | 更新远端字段，保留提交时的 `manualCategoryId`、`notes` 和 `lastViewedAt` | 删除 |
| 取消 Star | GitHub 确认成功后删除目标记录 | 不影响其他 ID |

同步和导入均插入新 ID，各自在一个事务中完成。归档顶层包含 `schemaVersion: 1`、`exportedAt`、`repositories`。日期导出为 UTC 整秒 ISO 8601。可选字段允许缺失或为 null。`htmlURL` 和 `ownerAvatarURL` 区分大小写。空文件、缺少必填字段、无效日期或不支持的版本均不写入数据库。空数组可以导入。

导出按 `fullName` 升序包含所有仓库，不受筛选条件影响。先缓冲写入目标目录内的临时文件，成功后替换目标 JSON。归档不包含设置或令牌。字段示例见 [archive-v1.json](../tests/archive-v1.json)。

## 筛选和排序

13 条自动分类规则按顺序首次匹配。手动分类优先，`__uncategorized__` 表示强制未分类。自动分类不读取备注。搜索按空白切词，所有词都须命中，范围包括名称、全名、描述、编程语言、主题和备注。

更新时间优先使用 `pushedAt`，缺失时取 `updatedAt`。加星时间缺失的记录始终排在最后。主排序字段相同时按全名升序，再按 ID 升序。筛选在内存中完成，界面只绘制可见的行。

## 构建与验证

[Cargo.toml](../Cargo.toml) 定义依赖和版本，[macos/Info.plist](../macos/Info.plist) 定义应用标识、构建号和系统要求。[打包脚本](../scripts/package-unsigned.sh) 生成应用、DMG、ZIP 和校验文件。开发命令见[贡献指南](../CONTRIBUTING.md)，交互验收见[界面清单](features/library.md)。
