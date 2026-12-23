# 仓库详情中的 README 预览

[仓库详情面板](../../src/ui/detail.rs)左侧显示仓库信息、分类和本地备注，右侧展示所选仓库的 README。README 加载期间或请求失败时，用户仍可修改分类和备注。

## 请求与生命周期

[GitHub 客户端](../../src/github.rs)校验仓库名称后，调用 `GET /repos/{owner}/{repo}/readme`，并设置请求头 `Accept: application/vnd.github.html+json`，以获取 GitHub 渲染的 HTML。认证凭据仅随 API 请求发送。

每次加载 README 都使用独立的结果通道。关闭详情面板、切换仓库、仓库更名或重新加载时，应用会丢弃上一次请求的接收端，防止迟到的响应覆盖当前内容。

| 状态 | 界面表现 |
| --- | --- |
| 离线浏览本地仓库 | 提示用户连接 GitHub 后查看 README |
| 正在请求 | 显示加载进度 |
| 返回 404 或响应正文为空白 | 提示未找到 README |
| 网络、认证、解码或渲染失败 | 按当前界面语言显示错误信息，并提供「重试」按钮 |
| 返回非空 HTML | 在原生预览区域展示 README |

## 渲染与链接处理

[readme.rs](../../src/readme.rs) 通过 Wry 在 CPUI 布局中嵌入 macOS WebKit 子视图。预览区域随窗口布局和应用外观调整。显示确认对话框时，应用会暂时隐藏子视图，关闭详情面板时将其移除。

[readme.css](../../src/readme.css) 提供浅色和深色样式，限制图片宽度，并允许超出预览区域的代码块和表格横向滚动。

- 预览区域禁用页面 JavaScript，请求资源时不发送来源页地址。
- 应用以 `https://raw.githubusercontent.com/{owner}/{repo}/HEAD/` 为基准地址解析图片和链接。
- 预览区域允许通过 HTTPS 加载图片，也支持使用 `data:` URL 内嵌图片。图片请求不携带 GitHub API 凭据。
- 应用只允许打开 HTTP 和 HTTPS 链接。指向 GitHub 原始文件的链接会转换为 `blob` 页面链接，指向仓库根目录的链接会转换为 `tree` 页面链接。转换时保留 URL 中的锚点。

## 验证方法

在仓库根目录运行 `cargo test --locked`。测试通过[模拟 HTTP 响应](../../src/github.rs)验证 README 缺失、正文为空、相对链接解析、锚点保留和不支持的 URL 协议拦截。

在 macOS 上还需验证以下交互。

1. 在 README 请求完成前切换仓库，确认预览区域只显示当前仓库的内容。
2. 在 README 加载失败时编辑备注，关闭并重新打开详情面板，确认修改已保存。
