<img src="assets/icon.svg" width="48" height="48" alt="">

# Astryx NSH

[English](README.md)

为 Native Shell 提供 Button、CheckboxInput 和 Dialog。Rust 构造器和 TSX 导入使用同一份 Rust 实现。本地文档提供中英文组件参考和单文件 TSX 编辑器。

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

把 `./scripts/site` 生成的整个 `dist/` 目录发布到静态托管平台，目录地址需返回对应的 `index.html`。同一份产物可放在域名根目录或 `/astryx-nsh/` 等子路径。从文档导航进入 **Playground**，或从组件页和主题页点「在 Playground 中打开」。进入后可直接切换空白、Button、CheckboxInput、Dialog 和主题示例。

## 开发与验证

```sh
./scripts/nsh run playground/Dialog.tsx --target macos
./scripts/nsh run examples/settings --target macos
```

第一条打开 TSX 设置示例，可把文件名换成 Button.tsx、CheckboxInput.tsx 或 Theme.tsx。第二条打开 Rust 设置应用，可以修改通知偏好或点击计数。两条命令分别在独立终端运行。修改 Rust 后，NSH 会重新构建原生宿主。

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

从独立 TSX 应用的目录执行 `/path/to/astryx-nsh/scripts/nsh add --path /path/to/astryx-nsh`，再从 `"astryx-nsh"` 导入 Button、CheckboxInput、Dialog 和 DialogHeader。每个 [TSX 示例](playground) 都可独立运行。已有路径依赖可执行同一条 add 命令，刷新锁文件中的 TSX 导出。使用同一 NSH checkout 的 Rust 应用，在 dependencies 中添加 `astryx-nsh = { path = "/path/to/astryx-nsh" }`。[Rust 设置页](examples/settings/src/lib.rs) 展示了如何组合这些组件。

## 主题与组件参考

设计基准为 [Meta Astryx d63c249](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11) 的 **Neutral 0.7.18**。首批控件覆盖本地组件文档列出的尺寸、基础颜色、变体和交互。禁用控件遵循 NSH 的键盘遍历规则，Tab 会跳过该控件。

### Button

[Button 示例](playground/Button.tsx) 可以试用四种变体、前置图标和尾部内容、纯图标、阴影、窄宽度、提示、加载和链接。纯图标和自定义可见内容都使用 `label` 作为读屏名称。`width` 支持点数和百分比字符串。

`onClick` 是 NSH 的激活事件，支持键盘、触屏和鼠标。异步操作与 `isLoading` 由应用管理。加载时按钮保持焦点和尺寸，向读屏报告忙碌，并拦住重复触发。`href` 的有效绝对地址遵循 NSH 的 `openUrl` 能力配置。应用可以在 `onClick` 中处理应用内路径。React 渲染器、HTML 表单属性和网页路由适配属于上游 Web 接口。

如果应用能在操作进行中处理再次触发，可以在 TSX 里设置 `isInterruptible`，或在 Rust 里使用 `.is_interruptible(true)`。

在宿主 nsh.json 的根部设置 `theme` 指向 [theme.json](playground/theme.json) 这类文件，或将其内容传给 `setTheme`。主题页列出了可覆盖的颜色。Destructive 按钮使用专用浅色底和文字，焦点环使用错误色。中英文组件页共用 TSX 源码、参与编译的 Rust 用例和从 Rust 注册表生成的 API 声明。添加控件时，在 [src/lib.rs](src/lib.rs) 注册组件，补充 Rust 和 TSX 示例，在 [copy.ts](web/site/src/lib/copy.ts) 补齐两种语言的说明，并在 [navigation.ts](web/site/src/lib/navigation.ts) 加入组件及其路由。

### CheckboxInput

TSX 可传入 `value={false}`、`value={true}` 或 `value="indeterminate"`。Rust 可使用 `checkbox_input(label).value(CheckboxInputValue::Indeterminate)`。点击整行或按空格会请求下一个布尔值。混合态会请求 `true`，调用方继续传入混合值时，控件仍显示混合态。紧凑的 `sm` 指示器为 20 点，默认 `md` 为 24 点。

用 `onChange={(checked, event) => …}` 处理请求。异步操作可放进 `changeAction`，需要取消时在 `onChange` 调用 `event.preventDefault()`。Rust 对应 `.on_change(|checked, event| …)` 和 `.change_action(CheckboxInputHandler::asynchronous(…))`。操作期间会显示请求值并阻止重复触发，最终值由应用决定。用 `status` 提供校验提示。

用 `labelIcon`、`isLabelHidden`、`description`、`width` 和 `status` 组合字段。NSH 0.6.0 将复选框渲染为可访问的视图，必填和只读通过辅助说明传达。Tab 会跳过禁用控件，禁用原因可通过辅助说明读取。

用 `onFocus` 和 `onBlur` 监听键盘焦点。用 `accessibilityDescription` 把额外的读屏说明放在字段说明和状态之前。`indicator` 接收装饰性 JSX，按内容尺寸布局。控件负责绘制焦点环，忙碌时显示加载指示器。字段宽度接受点数、百分比和 `"12rem"` 这样的根字体单位。

### Dialog

用 TSX 的 `isOpen` 或 Rust 的 `.is_open(…)` 控制可见状态，并处理 `onOpenChange(false)` 或 `.on_open_change(…)`。默认 `info` 接受 Escape 和遮罩点击，`form` 接受 Escape，`required` 通过明确的按钮操作关闭。

将 `DialogHeader` 放入 `header` 插槽后，标题保留在滚动正文上方。显式 `accessibilityLabel` 优先于标题。如果弹窗打开时标题栏可以被移除，请同步更新 `accessibilityLabel`。标准弹窗的首选宽度为 400 点，最大高度为可用区域的 75%。`padding={4}` 表示默认的 16 点，Rust 用 `.padding(DialogPadding::Four)`。`variant="fullscreen"` 填满宿主区域，`isInline` 将内容放在页面流中。

通过 `startContent` 和 `endContent` 配置首尾操作。传入标题栏自己的 `onOpenChange` 就会显示关闭按钮。可用 `closeLabel` 传入本地化文案。主题键包括 `astryx-dialog-overlay`、`astryx-dialog-header`、`astryx-dialog-header-start-content`、`astryx-dialog-header-title-block`、`astryx-dialog-header-end-content`、`astryx-dialog-header-subtitle` 和 `astryx-dialog-header-close-icon`。

需要命令式入口时，从 `"astryx-nsh"` 导入 `useImperativeDialog`，在页面里渲染 `dialog.element`。调用 `dialog.show(content, options?)` 打开或替换内容，调用 `dialog.hide()` 关闭，用 `dialog.isOpen` 读取状态。每次传入的选项会覆盖上一次对应的选项。受控写法见 [TSX 示例](playground/Dialog.tsx) 和 [Rust 示例](examples/settings/src/dialog.rs)。
