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
      "The default is Astryx Neutral. Buttons use accent and on-accent as a pair. CheckboxInput uses them for its checked indicator. Dialog reads surface, text and astryx-dialog-overlay. Provide light and dark entries in the root theme, or use setTheme at runtime.",
    tokenHelp:
      "Supported color keys include astryx-accent, astryx-on-accent, astryx-text, astryx-neutral, astryx-focus, astryx-border, astryx-surface, astryx-error and astryx-on-error. Buttons also read astryx-error-muted, astryx-on-error-muted, astryx-overlay-hover and astryx-overlay-pressed. CheckboxInput reads these status colors along with astryx-warning-muted, astryx-on-warning-muted, astryx-success-muted and astryx-on-success-muted. Its indicator and label also read astryx-background-muted, astryx-tint-hover, astryx-text-secondary and astryx-text-disabled.",
    Button: [
      "Choose from four variants and three sizes. Pass icon or endContent to add decorative content, or set isIconOnly for a square icon button. The label still names the control for screen readers.",
      "Press Space or Return to run onClick. Save demonstrates caller-controlled isLoading, which keeps focus and prevents repeat activations. isDisabled skips the button during Tab navigation.",
      "Set isInterruptible when a running action can be restarted. The application still owns the request and loading state.",
      "Set width to a number of points or a percentage. Focus a button with a truncated label to read it in a tooltip. Set href for link semantics and use onClick for in-app routing.",
    ],
    CheckboxInput: [
      "A controlled choice with a checked, unchecked or indeterminate value.",
      "Tab to the checkbox and press Space, or click its row. A mixed choice requests true and stays mixed until the application changes value. The sm and md indicators are 20 and 24 points.",
      "Pass description and status to explain the choice. Use isReadOnly to keep it focusable while preventing changes. NSH skips disabled choices during Tab traversal.",
      "Use changeAction for asynchronous work. Call event.preventDefault() in onChange to cancel the action. After it settles, the shown value comes from the application.",
      "Use onFocus and onBlur for keyboard focus changes, accessibilityDescription for additional screen-reader text, and indicator for custom artwork. Width accepts points, percentages, or rems.",
    ],
    Dialog: [
      "Open settings, change the option and save. Escape discards the draft.",
      "Set isOpen in the owner. The default info purpose requests onOpenChange(false) on Escape or a backdrop press. The form purpose accepts only Escape and required accepts explicit actions.",
      "Put DialogHeader in the header slot to keep the title above scrolling content. Use fullscreen to fill the host window or isInline to place the dialog in the page flow.",
      "DialogHeader accepts a subtitle and leading and trailing actions. Pass its onOpenChange to show a close button. Set padding to a spacing step, for example 4 for 16 points.",
      "Use useImperativeDialog to open a dialog with show(content, options), close it with hide(), and render its element.",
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
      "默认外观取自 Astryx Neutral。主按钮的背景和文字分别读取 accent 和 on-accent，CheckboxInput 的选中标记也读取这两个颜色。Dialog 读取 surface、text 和 astryx-dialog-overlay。可在根主题指定浅色和深色值，也可以调用 setTheme 实时切换。",
    tokenHelp:
      "支持 astryx-accent、astryx-on-accent、astryx-text、astryx-neutral、astryx-focus、astryx-border、astryx-surface、astryx-error 和 astryx-on-error。Button 还读取 astryx-error-muted、astryx-on-error-muted、astryx-overlay-hover 和 astryx-overlay-pressed。CheckboxInput 的状态栏也可覆盖 astryx-warning-muted、astryx-on-warning-muted、astryx-success-muted 和 astryx-on-success-muted，指示器和标签还读取 astryx-background-muted、astryx-tint-hover、astryx-text-secondary 和 astryx-text-disabled。",
    Button: [
      "提供四种变体和三档尺寸。用 icon 或 endContent 添加装饰内容，用 isIconOnly 显示方形纯图标按钮。读屏仍使用 label 中的名称。",
      "按空格或回车触发 onClick。Save 演示调用方控制的 isLoading，加载时保留焦点并阻止重复触发。Tab 会跳过 isDisabled 的按钮。",
      "如果运行中的操作可以重新发起，设置 isInterruptible。请求和加载状态仍由应用管理。",
      "width 可用点数或百分比。用键盘移到标签被截断的按钮上，可在提示里读到完整标签。设置 href 可获得链接语义，应用内路由可在 onClick 中处理。",
    ],
    CheckboxInput: [
      "由应用控制选中、未选中和混合三种状态。",
      "用 Tab 移到复选框后按空格，或点击整行。混合态会请求 true，应用更新 value 前仍保持混合。sm 指示器为 20 点，md 为 24 点。",
      "用 description 和 status 说明选项。isReadOnly 保持可聚焦并阻止修改。NSH 的 Tab 顺序会跳过禁用的选项。",
      "异步操作使用 changeAction。在 onChange 调用 event.preventDefault() 可以取消操作。操作结束后，控件显示应用提供的值。",
      "用 onFocus 和 onBlur 监听键盘焦点，用 accessibilityDescription 补充读屏说明，用 indicator 替换指示器。宽度支持点数、百分比和 rem。",
    ],
    Dialog: [
      "打开设置、更改选项并保存。按 Escape 可放弃本次修改。",
      "由调用方管理 isOpen。默认的 info 在按 Escape 或点击遮罩时请求 onOpenChange(false)。form 只接受 Escape，required 通过明确的按钮操作关闭。",
      "将 DialogHeader 放入 header 插槽，滚动正文时标题仍可见。fullscreen 填满宿主窗口，isInline 让弹窗进入页面流。",
      "DialogHeader 可配置副标题和首尾操作。传入标题栏自己的 onOpenChange 后显示关闭按钮。padding 使用间距档位，例如 4 表示 16 点。",
      "命令式调用用 useImperativeDialog。在页面里渲染 element，再用 show(content, options) 打开，用 hide() 关闭。",
    ],
  },
};
