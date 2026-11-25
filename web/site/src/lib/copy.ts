export const copy = {
  en: {
    navigation: "Documentation",
    guide: "Development",
    components: "Components",
    home: "Installation",
    theme: "Theme",
    playground: "Playground",
    sample: "Example",
    blank: "Blank",
    dark: "Dark",
    light: "Light",
    reset: "Reset",
    run: "Run",
    loading: "Loading runtime…",
    running: "Compiling…",
    ready: "Running",
    failed: "Error",
    edit: "Open in Playground",
    keys: "Keyboard",
    example: "Rust example",
    api: "TSX API",
    installIntro:
      "Build the local component library and open your first button.",
    themeIntro:
      "Set semantic colors at the application root. Every Astryx control reads the same tokens.",
    playgroundIntro:
      "Choose an example, edit App.tsx, then select Run to update the preview. Reset restores the selected example.",
    deploy: "Deploy the static site",
    deployHelp:
      "Publish the full dist/ directory from scripts/site to a static host that serves index.html for directory URLs. The site supports a domain root or a subdirectory. The Playground compiles TSX in the browser with WebAssembly and needs no application server.",
    install:
      "Install Git, rustup, Xcode Command Line Tools, Homebrew LLVM, Bun and Python 3. From the repository root, build the pinned NSH CLI and the static site.",
    after:
      "Open http://127.0.0.1:4173. To run the same Button example in a macOS window:",
    import:
      "In a separate NSH app, run the pinned CLI from the app directory. Replace the paths with the absolute paths to this checkout.",
    themeHelp:
      "The default is Astryx Neutral. Buttons use accent and on-accent as a pair. Checkbox uses them for its checked indicator. Dialog reads surface and text. Provide light and dark entries in the root theme, or use setTheme at runtime.",
    tokenHelp:
      "Supported color keys: astryx-accent, astryx-on-accent, astryx-text, astryx-neutral, astryx-focus, astryx-border, astryx-surface astryx-error and astryx-on-error.",
    Button: [
      "A labeled action in four variants and three sizes. The example keeps its count in an NSH signal.",
      "Tab to the button. Press Space or Return to activate it.",
    ],
    Checkbox: [
      "A controlled choice. Write the checked value from onChange back to your signal.",
      "Tab to the checkbox and press Space to toggle it.",
    ],
    Dialog: [
      "Open settings, change the option and save. Escape discards the draft.",
      "Tab stays in the open dialog. Escape or Save returns focus to Settings.",
    ],
  },
  zh: {
    navigation: "文档导航",
    guide: "开发指南",
    components: "组件",
    home: "安装",
    theme: "主题",
    playground: "Playground",
    sample: "示例",
    blank: "空白",
    dark: "深色",
    light: "浅色",
    reset: "重置",
    run: "运行",
    loading: "正在加载运行时…",
    running: "正在编译…",
    ready: "已运行",
    failed: "运行错误",
    edit: "在 Playground 中打开",
    keys: "键盘操作",
    example: "Rust 用法",
    api: "TSX API",
    installIntro: "在本地构建组件库，运行第一个按钮。",
    themeIntro: "在应用根部设置语义颜色，让所有 Astryx 组件使用同一套主题。",
    playgroundIntro:
      "选择示例并编辑 App.tsx，点击「运行」更新预览。「重置」可恢复所选示例。",
    deploy: "部署静态文档",
    deployHelp:
      "将 scripts/site 生成的 dist/ 整体发布到静态托管平台，目录地址需返回对应的 index.html。站点支持域名根目录和子路径。Playground 在浏览器里通过 WebAssembly 编译 TSX，无需应用后端。",
    install:
      "先安装 Git、rustup、Xcode 命令行工具、Homebrew LLVM、Bun 和 Python 3。在仓库根目录构建锁定版本的 NSH CLI 和静态站点。",
    after:
      "打开 http://127.0.0.1:4173。在 macOS 原生窗口运行相同的 Button 示例：",
    import:
      "从另一个 NSH 应用的目录运行以下命令，用本 checkout 的绝对路径替换示例路径。",
    themeHelp:
      "默认外观取自 Astryx Neutral。主按钮的背景和文字分别读取 accent 和 on-accent，Checkbox 的选中标记也读取这两个颜色。Dialog 读取 surface 和 text。可在根主题指定浅色和深色值，也可以调用 setTheme 实时切换。",
    tokenHelp:
      "支持的颜色名称为 astryx-accent、astryx-on-accent、astryx-text、astryx-neutral、astryx-focus、astryx-border、astryx-surface 、astryx-error 和 astryx-on-error。",
    Button: [
      "提供四种变体和三档尺寸。示例使用 NSH signal 记录点击次数。",
      "用 Tab 移到按钮，按空格或回车触发。",
    ],
    Checkbox: [
      "由应用控制选中状态。将 onChange 提供的 checked 值写回 signal 即可更新。",
      "用 Tab 移到复选框，按空格切换。",
    ],
    Dialog: [
      "打开设置、更改选项并保存。按 Escape 可放弃本次修改。",
      "打开后用 Tab 在弹窗内移动。按 Escape 或保存后，焦点回到设置按钮。",
    ],
  },
};
