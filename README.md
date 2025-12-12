# Hidesk Iced 示例运行指南

## 环境准备
- 安装/升级工具链：
  - `rustup update && rustup default stable`
  - 验证：`cargo -V && rustc -V`
- 如未安装 `rustup`：
  - Homebrew：`brew install rustup-init && rustup-init -y`
  - 或脚本：`curl https://sh.rustup.rs -sSf | sh -s -- -y`

## 快速运行
- 进入项目目录并运行：
  - `cd /Users/daye/hiy/rust/Hidesk && cargo run`
- 发布模式（更佳性能）：
  - `cargo run --release`

## 自动刷新运行（保存即重启）
- 安装工具：
  - `cargo install cargo-watch`
- 启动自动运行：
  - `cd /Users/daye/hiy/rust/Hidesk && cargo watch -q -x run`
- 已提供 VS Code 任务：
  - 命令面板 `Cmd+Shift+P` → `Run Task`
  - 选择 `Dev: Auto Run (cargo watch)` 或 `Dev: Auto Run Release (cargo watch)`

## VS Code 运行与调试
- 常规运行/调试：
  - 运行面板选择 `Run (Debug)` 或 `Run (Release)` → F5
- 测试调试：
  - 选择 `Debug Tests`
- 相关配置文件：
  - `/.vscode/launch.json`
  - `/.vscode/tasks.json`

## 功能说明
- 入口：`src/main.rs` 使用 `iced::run(update, view)`
- 点击切换文案：
  - 状态：`State { toggled: bool, username: String }`
  - 切换逻辑：点击按钮后切换 `toggled`，当为 `true` 时展示包含 `username` 的文案
- 文本与样式：
  - 使用 `text`、`Font::MONOSPACE`、`line_height(1.5)`、主题色 `Theme.palette().primary`
  - 居中：`container(...).center_x(Fill).center_y(Fill)`

## 更换窗口图标
- 方式一（推荐）：在项目根目录创建 `assets/icon.png`（建议 64×64 或 128×128），保存后自动生效
  - 位置：`assets/icon.png`
  - 加载逻辑：`src/main.rs:33-40` 优先加载文件，否则使用内置占位图标
- 如使用 `cargo watch`，保存 `icon.png` 后会自动重启应用

## 可能问题
- 如遇到 `edition2024` 相关报错，请先执行 `rustup update` 升级到最新稳定版，再运行 `cargo run`。
