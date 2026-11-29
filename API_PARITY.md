# 上游 API 对齐记录

本记录覆盖仓库已经提供的 Astryx 组件，不表示已移植整个上游组件库。这里的“已实现”指代码提供了相应契约；测试结果应以同一提交上的实际运行记录为准。

## 固定基线

| 来源 | 对齐版本 |
| --- | --- |
| Astryx Neutral | 0.7.18，提交 [`d63c24970f9ab1dc5e3024a7123ec7edee2a0f11`](https://github.com/meta/astryx/tree/d63c24970f9ab1dc5e3024a7123ec7edee2a0f11/packages/core/src) |
| Native Shell | 提交 [`b729299a018babf7c7b2e5530f9eec0c39bf2429`](https://github.com/longbridge/nsh/tree/b729299a018babf7c7b2e5530f9eec0c39bf2429)，由 [scripts/setup](scripts/setup) 固定 |
| 本地 NSH 源码 | `.local/nsh`；本轮对齐不修改该 checkout |

TSX 使用上游属性名；Rust 使用对应的 snake_case。保留的兼容别名不会覆盖显式提供的上游属性，包括显式的 `false`。React DOM 节点、事件对象与 hook 的运行时身份不属于原生组件的兼容承诺；普通数据、状态契约、节点内容、回调与可组合的交互仍需逐项实现，不能仅因实现较复杂就归为平台限制。

## 本轮实现范围

| 组件或公共能力 | 已实现的主要契约 |
| --- | --- |
| 回调与对象内节点 | [CallbackProp / SyncCallbackProp](src/components/callback.rs) 分别执行并等待真实 Rust future/JS Promise、读取同步返回值而不等待 Promise；尚未轮询或中途取消的同步回调请求不会串入后续调用；[NodeContent](src/components/node_content.rs) 接受字符串、数字、空值、数组、原生节点工厂与 JS 节点/访问器。对象内的 JSX 经注册的 native class 返回原值，再交给 NSH renderer 挂载。数组使用透明区域，不额外引入列布局。保留 JS 值身份，支持循环对象、函数和 renderer 的稳定更新。 |
| 语义图标输入 | [内部图标解析](src/components/icon_content.rs) 为 CheckboxInput.labelIcon 和菜单条目 icon 提供固定上游 29 个核心名称及 `numberInput:stepperDown` 扩展键的默认 SVG；未知名称不渲染，自定义节点保留。Button.icon、Banner.icon 和菜单 button.icon 仍按上游普通节点契约渲染，不自动解释字符串。图形沿用上游 [MIT 许可](docs/licenses/astryx-icons-MIT.txt)，没有新增公开 Icon 组件。 |
| Button | `onClick(event)` 与 `clickAction(event)` 共享可取消原生事件；同步 preventDefault 跳过 action，微任务取消不追溯，onClick 返回的 Promise 不会阻塞 action。`clickAction` 在 `onClick` 后执行，等待期间合并 `isLoading`、阻止重复激活，`isInterruptible` 允许多个未完成操作，成功或失败均释放忙碌状态；失败提供 `onActionError`。`isIconOnly` 不再依赖是否传入 icon。 |
| Banner | `title`、`description` 接受节点；`collapsible` 接受布尔值或 `{defaultIsOpen,isOpen,onOpenChange}`。配置优先于 `defaultOpen/open` 别名，受控切换只发出请求，回调为布尔值；关闭详情时恢复到披露按钮。 |
| ResizeHandle | `direction/isDisabled` 优先于 `axis/disabled`；支持 `position`、`pillPlacement`、`children` 以及 portable `resizable` props/region 对象。转发开始、移动、结束、取消；支持键盘步进、吸附点、Shift、有限边界、折叠/展开与 RTL。内联布局占 0/1pt，内部独立的 16pt 控件承担命中和键盘焦点。 |
| ScrollableArea | padding 使用每步 4pt 的 `SpacingStep`；逻辑边 > 轴 > 全部 padding。尺寸接受原生长度或百分比，支持 `isFullBleed` 和参与容器的 List padding 传播。 |
| Stack / StackItem | 共享 spacing、逻辑 padding、尺寸、对齐与语义标签；滚动模式和方向响应属性变化。 |
| List / ListItem | `onClick(event)` 自动启用交互，同步 `preventDefault()` 可取消后续 href 导航；`isDisabled/isSelected` 优先于旧别名；label/description/header 接受字符串或节点，字符串保留单行截断提示；first-line 对齐；ordered 语义；Phone/Pad 交互行用不占布局的 hit slop 补足 44pt，并约束连续行的内侧扩展；`edge` 优先于 `edgeCompensation`，参与容器提供 outset/bleed 所需 padding。 |
| List swipe | `createSwipe`、`Swipe`、`itemKey` 及兼容 `swipeActions/swipeBehavior`；leading/trailing、节点 icon、禁用与移除标记；touch/pen reveal/commit/full swipe、同动作 ID 的打开状态、RTL、同行互斥及标量/对象回调。触控板与完整重排另见下文。 |
| Popover | children 接受普通节点或触发器函数。函数提供可展开的 `ref`、`onClick`、`aria-haspopup`、`aria-expanded` 与 `aria-controls`。Rust 自定义触发器使用 `PopoverChildren::render` 与 `props.trigger_ref.attach`。content 可混合文本和自定义节点；支持 `isOpen/onOpenChange(next)`、逻辑 placement、alignment、尺寸、spacing、启用和关闭开关、role、底部面板与 adaptive presentation。dialog role 默认 `isModal=true`，以公共 `modal()` 包裹锚定 overlay，保留锚定并隔离背景焦点、输入和辅助功能。 |
| DropdownMenu | `button` 配置、`renderTrigger`（稳定且独立的触发器 `id` 和面板 `aria-controls`）、`isMenuOpen`、菜单尺寸、alignment、嵌套 `items` 与节点字段；item/submenu、checkbox item、group、radio group/item。基于公共 overlay/modal/sheet 实现 root popover/bottom-sheet/adaptive 与 submenu flyout/drill-in/adaptive；具有唯一 `id` 的数据行在重排时保留焦点和组件状态。header/footer 在滚动区外，菜单整体作为区域 Tab 顺序的一站；支持 delay/hideDelay、键盘首末/分页/typeahead、焦点返回。item 与数据 onClick 使用同步可取消事件，checkbox 默认保留菜单。 |
| Dialog / DialogHeader | `isOpen/onOpenChange`、`isInline`、`purpose`、standard/fullscreen、宽高和逻辑 position、spacing padding；header 的 title/subtitle/start/end 节点、边缘补偿、分隔线和关闭请求。 |
| ChatToolCalls | canonical expansion 状态、布尔回调、调用状态、稳定 key、stats/resultDetail 节点和自定义 renderer；`data: unknown` 保留原始 JS 身份，不强制 JSON 化。 |
| Markdown | canonical string children 优先于 source；链接回调同步返回严格的 `false` 取消导航，返回的 Promise 不延后或取消导航；sources/citationStyle、code/inlineCode/math/citation/image/hr renderer、源行信息；plugins 的 canonical AST transform、语法 tokenizer、extension renderer/toText；inlinePlugins、codeLanguages、sourceLines 和 headingLinks。各扩展的 Native/Web 范围见下文。 |
| Text / EmptyState | Text 的 `as="p"/"div"`；EmptyState `headingLevel` 为数字联合 `1…6`。保留已有文本样式、截断、紧凑布局和 action 顺序。 |
| CheckboxInput / Checkbox | 已集成 canonical `CheckboxInput`：三态 value、`onChange(checked,event)`/`changeAction`、共享可取消事件、乐观更新与并发 action 恢复、label/description、loading/disabled/read-only、htmlName、optional/required、width/size、focus/blur、labelIcon/status，以及 focus/blur/getValue 原生 ref。`Checkbox` 保留兼容适配；[详细映射](docs/checkbox-parity.md)。 |

TSX 中需要跨更新保留焦点的节点，应保持同一个 JSX 实例。示例将 Popover 的 Filters 触发按钮、DropdownMenu 的菜单项、Stack 的布局按钮和 EmptyState 的 actions 各创建一次，再传给组件。NSH 重新读取属性时，如果 getter 同时创建了新的节点，旧节点会随替换失去焦点。

## 有源码依据的边界

以下只记录具体不等价的契约。NSH 已有 async callback、pan、原生动画、modal 和 renderer；不能把这些能力整体列为缺失。

| 范围 | 剩余差异及原因 |
| --- | --- |
| 禁用控件的可聚焦性 | NSH `focus_stop` 强制排除 accessibility disabled 节点，即使显式 focusable；`ElementRef::focus` 也排除它们。Button、List、Menu 等不能同时保留真实 disabled 语义和上游 aria-disabled 的 Tab 行为。[props.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/props.rs#L604)、[element_ref.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/element_ref.rs#L242) |
| DOM 事件和任意 DOM 属性 | 原生 PressEvent 提供坐标、修饰键、次数，没有 React MouseEvent/HTMLElement 身份及可变的 `preventDefault/stopPropagation`。共享的可取消原生事件可以在组件层实现，CheckboxInput 和 Button 已提供这一行为；不能因此宣称拥有真实 DOM 事件身份。浏览器 `as` 自定义组件、任意 React refs/hooks 和 DOM 表单关联也不等于 NSH 原生 refs/styles。[ops.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/ops.rs#L770) |
| 链接的 target/rel | 原生 `open_url` 只有目的 URL，没有 browsing context 或 DOM anchor/router 配置。Button、List、菜单的原生 href 可用，不能把 target/rel 接收后静默忽略。[ambient.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/ambient.rs#L818) |
| HTML 表单与字段状态 | CheckboxInput 的 htmlName 提供事件 target 快照；自定义 view 不参与 FormData/HTML constraint validation。AccessibilityState 没有 required/read-only 专用字段，使用标签、描述和交互保护表达；不清空 disabled 状态来绕过焦点限制。[完整证据](docs/checkbox-parity.md) |
| CSS 长度 | DefiniteLength 的 JS codec接受数字和百分比字符串；Rust另有rem。width/height/position等不能接受任意 CSS calc/表达式。[length.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/geometry/length.rs)、[value.rs](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/value.rs#L352) |
| 双轴、overscroll、stickyContainment | Scroll 的单一 horizontal 标志描述一条轴；两层 Scroll 不等于同一双轴 viewport。Bounces 是橡皮筋视觉效果，不是祖先滚动链策略。公开 Scroll API 没有“内容装得下时仍保留 viewport、但不作为 sticky 边界”的开关。[Scroll](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/host.rs#L926)、[ScrollProp](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/ops.rs#L1990)、[sticky](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/style.rs#L2093) |
| Banner 任意原焦点 / Dialog 标题焦点 | NSH 不提供 FocusEvent.relatedTarget 或任意 activeElement 查询；Banner 可恢复已知披露按钮，整体移除可由应用 onDismiss 恢复已知控件。Dialog 不能实现“非 Tab stop 的 heading 仍可编程聚焦”这一 DOM 区别。[ElementRef focus](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/element_ref.rs#L242) |
| Popover 局部焦点与坐标 | modal=true 已实现。NSH 的 `ElementRef` 无法枚举任意子树的按钮或为外部 DOM 元素追加浏览器事件监听。上游 `anchorRef` 关联外部 HTML 按钮，以及从任意容器中查找后代触发器，都受此限制。自动聚焦当前落在 panel；任意 content 内第一个可聚焦后代没有公开查找/聚焦接口。modal=false 时 NSH overlay 的 Tab 顺序接在 trigger 后，没有独立于模态隔离的公开焦点圈定开关；上游仍会圈定 Tab。原生 PageSheet/FormSheet 内的 anchor 再打开 fullscreen modal 时，测量止于旧 Modal，而新 overlay 使用其 page 坐标，缺少跨原生坐标根变换。[Tab order](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/core/overlay.rs#L2086)、[measure](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/core/measure.rs#L371) |
| Markdown 富子节点的反向 renderer 桥 | 输入对象中的 JSX 已由 NodeContent 支持；相反方向，native TextView 创建的富段落子树没有 JS-owned NodeData，`ElementTarget::to_js` → `host.node_value` 在查不到该节点时返回 null。因此依赖完整富 children 回传的 link/heading/paragraph/blockquote JS renderer 仍未提供；不能拿纯字符串降级宣称等价。[node_value](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-js/src/dom.rs#L796) |
| List interactiveRef | 上游把整行激活委托给任意 HTMLElement。NSH `ElementTarget` 可引用跨 JS 节点，但没有公开的任意目标 semantic activate 命令；本地 ElementRef 的坐标 press 不能替代任意目标控件语义。 |
| List reorderable / animatedLayout | 完整协议要求任意行的临时副本、移除行原地折叠、穿越其他行的层级，以及限定 container 内的统一运动。公开 Children/Slot 没有任意子树复制/延迟销毁接口。NSH **已有**全局 create/update/delete layout animation 和局部 frame animation；这里不把普通动画或 pan 归为缺失，也不以仅能移动现存行的替代品宣称完整支持。[局部与全局动画区别](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/element_ref.rs#L307) |
| List swipe 的触控板与滚动协调 | WheelEvent 没有 gesture phase/momentum，也没有按方向决定的事件取消；在 scroller 下监听 wheel 会接管整段事件，不能透明地只接管横向、把纵向交还 scroller。当前提供 touch/pen pan。公开接口也缺任意祖先的滚动监听，无法完整复现“祖先滚动且焦点在外时关闭”。[WheelEvent](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/ops.rs#L882) |
| Text 的 TSX 行内组合 | 字符串、数字和 Rust 原生 span 可组成一个段落。TSX 自定义组件传入的 JSX 节点经 NSH renderer 挂载时会多一层 View，在段落中按内联附件排版。固定版 NSH 仅在 crate 内提供直接投放 JS Child 的构造器。需要段内字重或颜色变化时，可用一个 NSH Text 包含多个原生 span，再整体传给 Astryx Text。[Renderer::render](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/renderer.rs#L161)、[Child::js](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-core/src/element/builder.rs#L2986)、[TSX 示例](examples/text/App.tsx) |
| Text 断行与 tooltip | 公开段落策略不能完整表达 `wordBreak`/balance；任意 rich children 的精确截断检测没有未截断 attributed paragraph 对照，TextGeometry 的最后省略行范围也不等于真实显示字符范围。纯字符串截断 tooltip 保留。`as="label"` 没有对应的 WebElement/form-label 关联。 |
| 触摸命中区域 | 44pt 扩展按 Phone/Pad idiom 应用，并约束已知相邻行；固定 NSH 没有上游对整个页面外部交互邻居及每种 pointer 媒体条件的同等枚举/裁剪协议。混合输入平板的鼠标共享原生命中扩展，不宣称逐输入类型一致。 |
| 辅助功能关系和初始公告 | NSH 提供 described-by，但没有对应的 labelled-by 关系；节点内容的名称通过 text_content 在挂载/布局/聚焦时刷新，同尺寸内容变更可能滞后。EmptyState 没有公开的“首屏已呈现”信号区分初始挂载和延迟插入；提供显式 announceOnMount，内容变化仍公告。 |

## 可组合能力的实现原则

DropdownMenu 不再把 `nsh_base::Menu` 的私有 surface/导航 context 当成平台缺失，而是用 [menu_surface](src/components/menu_surface.rs) 组合公开 overlay、modal、sheet、键盘绑定和行顺序观察器。presentation、submenu delay/hideDelay、header/footer 与区域 Tab 行为属于本轮实现范围。Popover 的 isModal 和对象内 JSX 使用同样的判断原则：底层可组合实现的契约不能列入能力排除。

## Native 与 Web 的桥接范围

Native QuickJS 与 Web WASM 不是同一个 JsHost 实现。固定版本 QuickJS 实现了 `JsHost::invoke`，Web `Bindings` 没有覆写它；Web 底层私有 Value 调用能力的存在，不等于组件可以通过公共接口同步使用。[QuickJS](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-js/src/classes.rs#L1009)、[Web Bindings](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-platform-web/src/browser/bindings.rs)

- NodeContent 已改为两个宿主都提供的注册类静态方法 + renderer 路径，不再依赖 `slice.bind`/`invoke`。Chat 的 stats/resultDetail、Markdown source icon、菜单 option/button 内节点复用这一桥。
- DropdownMenu 的 `renderTrigger` 回传 onClick 在 Native 通过绑定的 class 方法接收可选 event，读取 defaultPrevented 和 detail；回调只入队，UI 状态变更由所属 owner 的任务执行，卸载后保留的函数不再操作状态。canonical `ref` 同样通过绑定方法取得真实自定义控件，关闭完成后读取最新 ref 恢复焦点；调用方应把 ref 与 onClick 一起传给控件。Rust 自定义触发器可用 `props.trigger_ref.attach(ElementRef)` 关联真实控件。自定义触发器在关闭后的新一轮渲染中读取最新 ref，Rust 通过 `focus_back` 恢复焦点，JS 通过控件的 `focus()` 恢复。两者都无法保证与关闭当次提交中其他焦点请求的优先合并。标准 button 使用稳定的原生 ref，在关闭当次提交中处理焦点。固定 Web 的 `new_function` 生成无参函数并丢弃实参，且没有公共 receiver 调用，回退可执行无参 action，但无法读取点击取消/输入方式，也无法从 ref 回调取得任意自定义控件并恢复焦点。这个边界仅限捕获 native 状态并接收 JS 参数的出站函数，不影响普通入站回调或 NodeContent。[Web makeFunction](https://github.com/longbridge/nsh/blob/b729299a018babf7c7b2e5530f9eec0c39bf2429/crates/nsh-platform-web/web/browser/modules.js#L17)
- JS action 在后续调用轮次执行，不能保证 React 原调用栈的 microtask 顺序；CheckboxInput 在 onChange 同步返回时捕获取消，稍后调用 preventDefault 不会取消 action。[具体时序](docs/checkbox-parity.md)
- 异步 action 用 `Callback::call_async` 等待 Promise，同步 handler 由 `SyncCallbackProp` 读取即时返回值；“NSH 没有 async callback”不成立。QuickJS 的 `Callback::call` 要求同步 native call frame，属性解码不保证处于该 frame；Web 的 `BrowserCallback::call_now` 可直接执行静态回调，不受这一 depth 限制，但仍不提供 receiver 调用。不能不区分宿主就用它替代 `invoke`。
- Markdown inlinePlugins 的 JS RegExp 和 grammar 式 codeLanguages 需要保留原始 JS 正则语义及 receiver 调用；当前 Native 路径可用，固定 Web 公共桥没有等价 receiver 调用。Web 应使用已支持的 tokenizer 形式，不能把换用另一种正则引擎称为语义对齐。
- sourceLines 提供 custom code/math/image/hr 的行号 payload，headingLinks 生成 ID/复制 permalink；默认 DOM 的 id/data-source-line stamping 与浏览器 hash 自动滚动没有原生对应。native_id 是原生节点命名，不是任意 DOM id/data 属性。
- 普通插件数据、AST transform、renderer、tokenizer 以及 Symbol host 解码使用公开桥接接口。Chromium 回归覆盖 Button 异步 action、重复点击与拒绝后重试，以及 Popover、DropdownMenu 的键盘导航、焦点和锚定位置。各宿主的微任务时序与自定义 ref 限制见上文。
- 原生 Rust closure/node factory 可以直接用于 Rust builder。将这些 Rust 扩展值再导出为 JS 函数或 JSX 不属于上游组件属性契约；当前 `CallbackProp`/`NodeContent::to_js` 未提供这一额外转换，不能据此归因于 NSH 无法导出 native callback。

## 集成与验证

工作区编译、JSX 属性声明、原生交互与 WASM 编译分别检查。可从仓库根目录复现：

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p astryx-nsh
cargo check --locked -p astryx-nsh --lib --target wasm32-unknown-unknown
./scripts/nsh check examples
./scripts/nsh check tests
./scripts/nsh test tests/checkbox-bridge.test.ts
```

组件内容和自定义触发器的挂载、属性展开、更新与焦点恢复见 [tests/content_nodes.rs](tests/content_nodes.rs)、[tests/popover_render.rs](tests/popover_render.rs)。其他回归位于 [tests/controls_api.rs](tests/controls_api.rs)、[tests/button_events.rs](tests/button_events.rs)、[tests/node_content.rs](tests/node_content.rs)、[tests/overlay_api.rs](tests/overlay_api.rs)、[tests/list.rs](tests/list.rs)、[tests/list_swipe.rs](tests/list_swipe.rs)、[tests/stack.rs](tests/stack.rs)、[tests/markdown.rs](tests/markdown.rs)、[tests/markdown_plugins.rs](tests/markdown_plugins.rs)。仓库另有按平台运行的窗口和浏览器交互测试。

固定基线验证通过 76 个 Rust 用例、9 个 Checkbox JS 桥接用例，以及 macOS 桌面模式下 27 套示例的 42 个交互用例。Playground 的 WASM 发布构建和 34 页文档站静态构建均通过。Chromium 用例见 [Button](tests/button_async.py)、[Popover](tests/popover.py) 和 [DropdownMenu](tests/dropdown_menu.py)。
