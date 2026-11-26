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
      "Supported color keys include astryx-accent, astryx-on-accent, astryx-text, astryx-neutral, astryx-focus, astryx-border, astryx-surface, astryx-error and astryx-on-error. Buttons also read astryx-error-muted, astryx-on-error-muted, astryx-overlay-hover and astryx-overlay-pressed.",
    Button: [
      "Choose from four variants and three sizes. Pass icon or endContent to add decorative content, or set isIconOnly for a square icon button. The label still names the control for screen readers.",
      "Press Space or Return to run onClick. Save demonstrates caller-controlled isLoading, which keeps focus and prevents repeat activations. isDisabled skips the button during Tab navigation.",
      "Set isInterruptible when a running action can be restarted. The application still owns the request and loading state.",
      "Set width to a number of points or a percentage. Focus a button with a truncated label to read it in a tooltip. Set href for link semantics and use onClick for in-app routing.",
    ],
    Checkbox: [
      "A controlled choice. Write the checked value from onChange back to your signal.",
      "Use indeterminate for a partial selection. Activating a mixed checkbox requests checked: true. Clear indeterminate when applying the change. Choose sm for a compact row or keep the default md.",
      "Tab to the checkbox and press Space to toggle it.",
    ],
    Dialog: [
      "Open settings, change the option and save. Escape discards the draft.",
      "Tab stays in the open dialog. Escape or Save returns focus to Settings.",
      "Long content scrolls below the title. Set dismissOnBackdrop to false to keep the dialog open when someone clicks outside. Escape still requests dismissal.",
    ],
    Popover: [
      "Show interactive content next to a button. The panel opens below the trigger, aligned to its start, and flips to fit when needed.",
      "Press Space or Return on Filters. A named panel receives focus and Tab reaches its controls. Escape or Done restores keyboard focus when it was inside the panel. Clicking Refresh also closes the panel and activates Refresh on desktop.",
      "Set open and handle onOpenChange to control visibility, as in Filters. Details keeps its own open state. Omit label when the content supplies its own popup role and focus behavior.",
    ],
    ScrollableArea: [
      "A named native viewport for content that exceeds its available space. Give it a bounded height for the default block axis or a bounded width for the inline axis. Padding moves with the content and is measured in points. Each viewport scrolls along one axis, with scrollbars and nested scroll behavior provided by NSH.",
      "Tab reaches the viewport when its content overflows. Use Up and Down for the block axis or Left and Right for the inline axis. If the content shrinks while the viewport has keyboard focus, it stays focused until you move on. Choose role=\"region\" for important landmarks and give every viewport a descriptive label.",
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
      "支持 astryx-accent、astryx-on-accent、astryx-text、astryx-neutral、astryx-focus、astryx-border、astryx-surface、astryx-error 和 astryx-on-error。Button 还读取 astryx-error-muted、astryx-on-error-muted、astryx-overlay-hover 和 astryx-overlay-pressed。",
    Button: [
      "提供四种变体和三档尺寸。用 icon 或 endContent 添加装饰内容，用 isIconOnly 显示方形纯图标按钮。读屏仍使用 label 中的名称。",
      "按空格或回车触发 onClick。Save 演示调用方控制的 isLoading，加载时保留焦点并阻止重复触发。Tab 会跳过 isDisabled 的按钮。",
      "如果运行中的操作可以重新发起，设置 isInterruptible。请求和加载状态仍由应用管理。",
      "width 可用点数或百分比。用键盘移到标签被截断的按钮上，可在提示里读到完整标签。设置 href 可获得链接语义，应用内路由可在 onClick 中处理。",
    ],
    Checkbox: [
      "由应用控制选中状态。将 onChange 提供的 checked 值写回 signal 即可更新。",
      "部分选中时设置 indeterminate。激活混合状态的复选框会请求 checked: true，应用接收后清除 indeterminate。紧凑行可用 sm，默认尺寸为 md。",
      "用 Tab 移到复选框，按空格切换。",
    ],
    Dialog: [
      "打开设置、更改选项并保存。按 Escape 可放弃本次修改。",
      "打开后用 Tab 在弹窗内移动。按 Escape 或保存后，焦点回到设置按钮。",
      "内容过长时可在标题下滚动。设置 dismissOnBackdrop 为 false 后，点击弹窗外部不会发出关闭请求，Escape 仍可请求关闭。",
    ],
    Popover: [
      "在按钮旁展示可交互内容。面板默认在按钮下方，沿起始边对齐，空间不足时会翻转。",
      "在 Filters 按空格或回车，有名称的面板会获得焦点，随后可用 Tab 进入面板内的控件。焦点在面板内时，按 Escape 或选择 Done 会恢复键盘焦点。在桌面端点击 Refresh 会关闭面板并执行刷新。",
      "Filters 通过 open 和 onOpenChange 由应用控制，Details 由组件自行管理开关。如果内容自行提供弹层角色和焦点行为，可省略 label。",
    ],
    ScrollableArea: [
      "为超出可用空间的内容提供带名称的原生滚动区域。默认沿纵向滚动，需要限定高度。设为 inline 时沿横向滚动，需要限定宽度。内边距以点为单位，随内容一起滚动。每个区域沿单轴滚动，滚动条和嵌套滚动行为由 NSH 提供。",
      "内容溢出时，Tab 会移到滚动区域。用上下方向键纵向滚动，或用左右方向键横向滚动。用键盘聚焦后，即使内容缩短，焦点也会保留到你移走为止。为每个区域提供描述性 label，仅对重要地标设置 role=\"region\"。",
    ],
  },
};
