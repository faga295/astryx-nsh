<img src="docs/assets/icon.svg" width="64" height="64" alt="Astryx NSH">

# Astryx NSH

**将 Astryx 设计带入原生界面。**

基于 [Meta Astryx](https://github.com/meta/astryx) 设计体系，为 [Native Shell](https://github.com/longbridge/nsh) 打造的 UI 组件库。使用 Rust 或 TSX 构建界面，共享同一份 Rust 实现，并通过中英文文档和在线编辑器探索用法。

[English](README.md) · [快速开始](#快速开始) · [Roadmap](https://github.com/faga295/astryx-nsh/issues/1) · [参与贡献](#参与贡献)

## 快速开始

在 macOS 上构建文档需要 Git、rustup、Xcode 命令行工具、Homebrew LLVM（`brew install llvm`）、Bun 和 Python 3。安装后运行：

```sh
git clone https://github.com/faga295/astryx-nsh.git
cd astryx-nsh
./scripts/setup
./scripts/site
python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
```

打开[本地文档](http://127.0.0.1:4173/)或 [Playground](http://127.0.0.1:4173/playground/)，浏览示例、编辑 TSX 并在浏览器中运行。两者均支持简体中文和英文。

安装脚本按 `rust-toolchain.toml` 准备 Rust 环境，再从 crates.io 安装与 Cargo 锁定的 `nsh-core` 同版本的 CLI。修改 Rust 或示例后，重新执行 `./scripts/site`。如需部署文档，将生成的 `dist/` 目录发布到静态托管平台，并让目录地址返回对应的 `index.html`。

## 接入项目

在 TSX 应用目录中直接从 crates.io 安装 `astryx-nsh`：

```sh
nsh add astryx-nsh
```

也可以从 GitHub 安装，或在本地开发时通过路径依赖接入：

```sh
nsh add github:faga295/astryx-nsh
# 本地源码目录
nsh add --path /path/to/astryx-nsh
```

随后即可在 TSX 文件中从 `"astryx-nsh"` 导入。使用相同 NSH 版本的 Rust 应用，在 `Cargo.toml` 中添加：

```toml
[dependencies]
astryx-nsh = "0.1"
```

在 Rust 中嵌入编译好的 TSX 应用时，可用 `astryx_nsh::package_ui_sets()` 注册基础控件和安装包的原生 UI 集 `astryx-nsh/native`。TSX 中可以从 `"astryx-nsh"` 或 `"astryx-nsh/Table"` 导入 Table 插件。

Web 应用使用该入口时，固定版 NSH 打包器会加载整个原生模块。打包器提示，生成站点的脚本策略需要 `blob:` 和 `'unsafe-inline'`。禁止内联脚本的站点仍有兼容性差异。

完整用法见[组件示例](docs/examples)。每个组件都有可直接运行的 TSX 应用，Rust 示例放在同一个组件目录，并有自己的 NSH 启动入口。

安装完成后，在仓库根目录运行以下命令即可启动 Resize Handle 的 TSX 或 Rust 示例。NSH 默认选择当前系统的原生宿主。给 TSX 示例指定 `--target web` 可以在浏览器中运行。

```sh
nsh run docs/examples/resize-handle
nsh run docs/examples/resize-handle/rust
```

## Roadmap

计划、优先级和实现进展统一在 [Roadmap issue](https://github.com/faga295/astryx-nsh/issues/1) 中跟踪。

## 参与贡献

欢迎报告问题、改进文档和提交 Pull Request。开始前，请先查看[已有 issues](https://github.com/faga295/astryx-nsh/issues) 和路线图。

修改时保持 Rust 与 TSX 行为一致，同步更新中英文文档；涉及界面交互时，验证键盘、焦点和无障碍行为。完成安装后，按改动范围运行相关检查：

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p astryx-nsh
nsh check docs/examples
nsh check tests/e2e
nsh test tests/e2e/checkbox-bridge.test.ts
./scripts/test-native tests/e2e/native/resize-handle/App.test.ts --target macos
./scripts/test-native tests/e2e/native/resize-handle/rust/example.test.ts --target macos
./scripts/test-native --target macos
```

| 目录 | 内容 |
| --- | --- |
| [src/](src) | Rust NSH 组件、主题和单元测试 |
| [docs/](docs) | [Astro 文档站](docs/site)、[Playground 的 WASM 运行时](docs/runtime)和[可运行的 Rust、TSX 示例](docs/examples) |
| [tests/](tests) | Cargo 集成测试，覆盖 Rust API 和无窗口组件交互 |
| [tests/e2e/](tests/e2e) | TSX 桥接测试、[原生窗口测试](tests/e2e/native)和 [Chromium 浏览器测试](tests/e2e/browser) |

安装 Python Playwright 和 Chromium，在 4173 端口启动构建好的文档站后，可以运行 `python3 tests/e2e/browser/playground.py` 验证 Playground。

新增组件时，把 TSX 入口放在 `App.tsx`，Rust 的 `scene()` 放在 `rust/example.rs`。以 `resize-handle` 目录为例，Rust 应用的 `nsh.json` 指定生成的入口 `ResizeHandleExample`。在[组件文档条目](docs/site/src/catalog)里填入这两个文件相对于 `docs/` 的路径。

## 致谢

基于 [Native Shell](https://github.com/longbridge/nsh) 构建，以 [Astryx Neutral 0.7.18](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) 为视觉参考。
