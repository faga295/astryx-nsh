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
    behavior: "Behavior",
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
    Text: [
      "Use Text for plain body copy, labels, supporting copy, code, and display text. Pass the string as content. The type defaults to body, and size, weight, and color can override the type defaults.",
      "Static text stays out of the Tab order. Assistive technology can read the whole string even when maxLines limits what is visible.",
      "The container sets the available width. Text wraps using NSH layout and adds a trailing ellipsis at maxLines. Provide a separate, labeled control when readers need to expand clamped text, as in this example.",
      "Supporting text uses astryx-text-secondary, placeholder shares that color, and disabled uses astryx-text-disabled. Use type or color inherit to keep the parent’s typography or foreground.",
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
    behavior: "组件行为",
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
    Text: [
      "用 Text 显示纯文本正文、标签、辅助说明、代码和大字。用 content 传入字符串。type 默认为 body，可用 size、weight 和 color 覆盖对应样式。",
      "Tab 会跳过静态文本。即使 maxLines 限制了可见行数，辅助技术仍可读取完整文字。",
      "可用宽度由容器决定，Text 由 NSH 排版和换行，到达 maxLines 时在末尾显示省略号。如需让读者展开全文，请像示例一样提供有明确标签的独立控件。",
      "辅助文字读取 astryx-text-secondary，占位文字使用同一颜色，禁用色读取 astryx-text-disabled。将 type 或 color 设为 inherit，可保留父级的排版或前景色。",
    ],
  },
};
