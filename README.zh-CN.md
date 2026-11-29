<img src="assets/icon.svg" width="64" height="64" alt="Astryx NSH">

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

完整用法见[组件示例](examples)。每个组件都有可直接运行的 TSX 应用，Rust 示例放在同一个组件目录，并有自己的 NSH 启动入口。

在仓库根目录运行一次 `./scripts/setup`，然后启动 Resize Handle 的 TSX 或 Rust 示例。NSH 默认选择当前系统的原生宿主。给 TSX 示例指定 `--target web` 可以在浏览器中运行。

```sh
./scripts/nsh run examples/resize-handle
./scripts/nsh run examples/resize-handle/rust
```

## CheckboxInput

TSX 使用 `CheckboxInput`，Rust 使用 `checkbox_input`。公开契约以固定的 Astryx Core/Neutral 0.7.18 源码为准：`value` 接收布尔值或 `"indeterminate"`，先调用 `onChange(checked, event)`，再调用可选的异步 `changeAction`；`event.preventDefault()` 可取消后者。禁用输入保留真实 disabled 无障碍语义。固定 NSH 会将它们排除在键盘焦点之外，这与上游不同；禁用原因仍可通过悬停及无障碍描述获取，见[附源码依据的平台限制](docs/checkbox-parity.md)。

[TSX 示例](examples/checkbox/App.tsx)与 [Rust 示例](examples/checkbox/rust/example.rs)覆盖混合值、焦点、只读和加载状态、取消、乐观保存及失败恢复。双语[组件文档](web/site/src/catalog/checkbox.json)说明默认值和组合规则。`Checkbox` 保留为兼容适配层，新代码应迁移到 `CheckboxInput`。运行 `cargo run --locked --example declarations` 可生成 TypeScript 声明。 原生回调目标是状态快照而非 DOM 输入；React DOM ref/CSS 与原生无障碍状态的平台映射见组件文档。

## Roadmap

计划、优先级和实现进展统一在 [Roadmap issue](https://github.com/faga295/astryx-nsh/issues/1) 中跟踪。

## 参与贡献

欢迎报告问题、改进文档和提交 Pull Request。开始前，请先查看[已有 issues](https://github.com/faga295/astryx-nsh/issues) 和路线图。

修改时保持 Rust 与 TSX 行为一致，同步更新中英文文档；涉及界面交互时，验证键盘、焦点和无障碍行为。完成安装后，按改动范围运行相关检查：

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p astryx-nsh
./scripts/nsh check examples
./scripts/nsh check tests
./scripts/nsh test tests/checkbox-bridge.test.ts
./scripts/test-native tests/native/checkbox/App.test.ts --target macos
./scripts/test-native tests/native/checkbox/rust/example.test.ts --target macos
./scripts/test-native tests/native/resize-handle/App.test.ts --target macos
./scripts/test-native tests/native/resize-handle/rust/example.test.ts --target macos
./scripts/test-native --target macos
```

[examples/](examples) 存放可直接运行的示例。Cargo 运行 [src/](src) 内的单元测试和 [tests/](tests) 中的 Rust 测试，后者通过 NSH 的无窗口驱动验证组件交互。[tests/native/](tests/native) 下的原生测试会打开对应示例的真实窗口。浏览器测试用 Python Playwright 在 Chromium 中验证正在运行的文档站。

新增组件时，把 TSX 入口放在 `App.tsx`，Rust 的 `scene()` 放在 `rust/example.rs`。以 `resize-handle` 目录为例，Rust 应用的 `nsh.json` 指定生成的入口 `ResizeHandleExample`。在[组件文档条目](web/site/src/catalog)里填入这两个文件的路径。

## 致谢

基于 [Native Shell](https://github.com/longbridge/nsh) 构建，以 [Astryx Neutral 0.7.18](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) 为视觉参考。
