<img src="assets/icon.svg" width="64" height="64" alt="Astryx NSH">

# Astryx NSH

**将 Astryx 设计带入原生界面。**

基于 [Meta Astryx](https://github.com/meta/astryx) 设计体系，为 [Native Shell](https://github.com/longbridge/nsh) 打造的 UI 组件库。使用 Rust 或 TSX 构建界面，共享同一份 Rust 实现，并通过中英文文档和在线编辑器探索用法。

[English](README.md) · [快速开始](#快速开始) · [Roadmap](https://github.com/faga295/astryx-nsh/issues/1) · [参与贡献](#参与贡献)

## 快速开始

当前本地开发流程面向 macOS。安装 Git、rustup、Xcode 命令行工具、Homebrew LLVM（`brew install llvm`）、Bun 和 Python 3，然后执行：

```sh
git clone https://github.com/faga295/astryx-nsh.git
cd astryx-nsh
./scripts/setup
./scripts/site
python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
```

打开[本地文档](http://127.0.0.1:4173/)或 [Playground](http://127.0.0.1:4173/playground/)，浏览示例、编辑 TSX 并在浏览器中运行。两者均支持简体中文和英文。

安装脚本会准备固定版本的 NSH 和 Rust 工具链。修改 Rust 或示例后，重新执行 `./scripts/site`。如需部署文档，将生成的 `dist/` 目录发布到静态托管平台，并让目录地址返回对应的 `index.html`。

## 接入项目

目前通过本地依赖接入。完成安装后，在 TSX 应用目录中执行：

```sh
/path/to/astryx-nsh/scripts/nsh add --path /path/to/astryx-nsh
```

随后即可在 TSX 文件中从 `"astryx-nsh"` 导入。使用同一 NSH checkout 的 Rust 应用，在 `Cargo.toml` 中添加：

```toml
[dependencies]
astryx-nsh = { path = "/path/to/astryx-nsh" }
```

完整用法见 [TSX 示例](playground)和 [Rust 示例应用](examples/settings)。

运行 `./scripts/nsh run playground/ResizeHandle.tsx --target macos`，用鼠标或键盘调整侧栏宽度和控制台高度。本地 [Resize Handle 文档](http://127.0.0.1:4173/resize-handle/)包含 Rust 和 TSX 用法。

## Roadmap

计划、优先级和实现进展统一在 [Roadmap issue](https://github.com/faga295/astryx-nsh/issues/1) 中跟踪。

## 参与贡献

欢迎报告问题、改进文档和提交 Pull Request。开始前，请先查看[已有 issues](https://github.com/faga295/astryx-nsh/issues) 和路线图。

修改时保持 Rust 与 TSX 行为一致，同步更新中英文文档；涉及界面交互时，验证键盘、焦点和无障碍行为。完成安装后，按改动范围运行相关检查：

```sh
cargo check --locked --workspace --all-targets
./scripts/nsh check playground
./scripts/nsh test playground/controls.test.ts --target macos
./scripts/nsh test examples/settings/settings.test.ts --target macos
```

浏览器验证脚本位于 [tests/playground.py](tests/playground.py)，使用 Python Playwright 和 Chromium，连接已启动的本地文档站。

## 致谢

基于 [Native Shell](https://github.com/longbridge/nsh) 构建，以 [Astryx Neutral 0.7.18](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) 为视觉参考。
