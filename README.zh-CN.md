<img src="assets/icon.svg" width="48" height="48" alt="">

# Astryx NSH

[English](README.md)

为 Native Shell 提供 Button、Checkbox 和 Dialog。Rust 构造器和 TSX 导入使用同一份 Rust 实现。本地文档提供中英文组件参考和单文件 TSX 编辑器。

## 在 macOS 本地启动

安装 Git、rustup、Xcode 命令行工具、Homebrew LLVM（`brew install llvm`）、Bun 和 Python 3。在 checkout 根目录执行：

```sh
./scripts/setup
./scripts/site
python3 -m http.server 4173 --bind 127.0.0.1 --directory dist
```

打开 [Button 文档](http://127.0.0.1:4173/) 或 [空白 Playground](http://127.0.0.1:4173/playground/)。把计数增量从 1 改成 2，点「运行」，再点两次 Add，计数应为 4。语法错误会显示在编辑器下方，修正后可再次运行。「重置」恢复当前页示例。切换语言会保留当前页面和编辑内容。

安装脚本用 Rust 1.99.1 在 `.local/nsh` 构建 NSH `0.6.0`，固定提交为 `b729299a018babf7c7b2e5530f9eec0c39bf2429`。从任意目录调用 scripts/nsh 都会使用该版本。`./scripts/site` 用 Bun 安装锁定的依赖并检查 Astro 项目，将静态页面和 Tailwind CSS 构建到 `dist/`。脚本同时将 NSH 编译器、基础组件和本库的 Rust 组件链接进 WASM，供浏览器直接编译编辑后的 App.tsx。修改 Rust 或示例后重新构建并刷新页面。

## 部署文档站

把 `./scripts/site` 生成的整个 `dist/` 目录发布到静态托管平台，目录地址需返回对应的 `index.html`。同一份产物可放在域名根目录或 `/astryx-nsh/` 等子路径。从文档导航进入 **Playground**，或从组件页和主题页点「在 Playground 中打开」。进入后可直接切换空白、Button、Checkbox、Dialog 和主题示例。

## 开发与验证

```sh
./scripts/nsh run playground/Dialog.tsx --target macos
./scripts/nsh run examples/settings --target macos
```

第一条打开 TSX 设置示例，可把文件名换成 Button.tsx、Checkbox.tsx 或 Theme.tsx。第二条打开 Rust 设置应用，可以修改通知偏好或点击计数。两条命令分别在独立终端运行。修改 Rust 后，NSH 会重新构建原生宿主。

```sh
cargo check --locked --workspace --all-targets
./scripts/nsh check playground
./scripts/nsh test playground/controls.test.ts --target macos
./scripts/nsh test examples/settings/settings.test.ts --target macos
```

保持静态站点运行，用 Chromium 验证编辑、错误恢复、键盘、主题和语言切换：

```sh
python3 -m venv .local/qa
.local/qa/bin/pip install playwright
.local/qa/bin/python -m playwright install chromium
.local/qa/bin/python tests/playground.py
```

可用 `SITE_URL` 指定本地地址，用 `CHROMIUM` 指定已有浏览器可执行文件。

## 接入本地组件库

从独立 TSX 应用的目录执行 `/path/to/astryx-nsh/scripts/nsh add --path /path/to/astryx-nsh`，再从 `"astryx-nsh"` 导入 Button、Checkbox 和 Dialog。每个 [TSX 示例](playground) 都可独立运行。使用同一 NSH checkout 的 Rust 应用，在 dependencies 中添加 `astryx-nsh = { path = "/path/to/astryx-nsh" }`。[Rust 设置页](examples/settings/src/lib.rs) 使用了三个公开构造器。

## 主题与组件参考

设计基准为 [Meta Astryx d63c249](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) 的 **Neutral 0.7.18**。首批控件覆盖本地组件文档列出的尺寸、基础颜色、变体和交互。禁用控件遵循 NSH 的键盘遍历规则，Tab 会跳过该控件。

在宿主 nsh.json 的根部设置 `theme` 指向 [theme.json](playground/theme.json) 这类文件，或将其内容传给 `setTheme`。主题页列出了可覆盖的颜色。主按钮、复选框选中标记和键盘焦点轮廓默认使用同一主色。中英文组件页共用 TSX 源码、参与编译的 Rust 用例和从 Rust 注册表生成的 API 声明。添加控件时，在 [src/lib.rs](src/lib.rs) 注册组件，补充 Rust 和 TSX 示例，在 [copy.ts](web/site/src/lib/copy.ts) 补齐两种语言的说明，并在 [navigation.ts](web/site/src/lib/navigation.ts) 加入组件及其路由。
