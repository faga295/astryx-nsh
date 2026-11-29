# CheckboxInput on the pinned NSH runtime

Astryx reference: Core/Neutral 0.7.18,
`d63c24970f9ab1dc5e3024a7123ec7edee2a0f11`.
NSH reference: unmodified 0.6.0,
`b729299a018babf7c7b2e5530f9eec0c39bf2429`.

This implementation uses the pinned NSH source without patches. It preserves
actual disabled accessibility rather than clearing that state to make a control
appear focusable.

## Supported contract

`CheckboxInput` exposes label/hidden label/description, tri-state value,
onChange/changeAction, loading/disabled/read-only, htmlName/disabledMessage,
optional/required, width/size, focus/blur callbacks, labelIcon and status.
Callbacks share a cancellable event and receive positional arguments. Async
actions support optimistic values, overlapping action lifetimes and rejection
recovery. `Checkbox` remains an adapter for the original contract.

The labelIcon input resolves the fixed upstream semantic names to decorative SVGs;
unknown names render nothing. Native JSX content remains unchanged. Rust uses
NodeContent::from("check") for a name or NodeContent::new for a node factory.

The public native ref provides focus, blur and displayed-value inspection.
Calling focus requests focus from NSH; it does not override NSH's disabled rule.

## Change lifecycle ownership

The private `checkbox/change.rs` module owns activation guards, callback
snapshots, cancellation decisions and overlapping action lifetimes. The view
requests activation and reads the displayed value and busy state. A pending
action does not by itself make the input busy: the owner can adopt the optimistic
value and allow another activation. When the whole action group settles, the
input displays the latest controlled value. See the [glossary](../GLOSSARY.md).

The Rust/JS callback adapters retain responsibility for sealing cancellation at
synchronous callback return. `JsSync` still owns the host-specific dispatch
mechanics; moving the lifecycle does not change the bridge-turn limits below.

## Source-backed platform limits

All NSH paths below refer to the unmodified commit above.

| Upstream behavior | Fixed NSH evidence | Mapping used here |
| --- | --- | --- |
| Disabled checkbox stays focusable | `crates/nsh-core/src/props.rs:595–605`, `ViewProps::focus_stop`, requires `!accessibility.state.disabled` even for `focusable(true)`. `crates/nsh-platform-web/web/nsh.js`, `updateFocusable`, applies the same exclusion. | Preserve true disabled state and block activation. Tab skips the control; programmatic focus is not forced. The reason remains available on hover and in its accessibility description. |
| HTML name, native form participation and constraint validation | `crates/nsh-platform-web/web/nsh.js` renders ordinary views as non-input elements; `updateAria` projects supported accessibility props. The custom-view API has no checkbox form participant or form-name/required metadata. | `htmlName` is present in the event target snapshot. The custom view does not join FormData or enforce browser constraint validation. |
| Dedicated required/read-only accessibility attributes | `crates/nsh-core/src/props.rs:213–240`, `AccessibilityState`, has disabled/checked/busy/invalid but no required/read-only fields. | Required/optional labels and read-only descriptions remain available; read-only activation is blocked at full opacity. Dedicated required/read-only backend attributes are not fabricated. |
| Same-stack JS action invocation | `crates/nsh-js/src/host.rs:983–1001`, `Host::run_posted`, dispatches queued callbacks and then drains microtasks before the Rust continuation. `crates/nsh-js/src/classes.rs`, `JsCallback::call_now`, only allows synchronous calls inside a JS native-call context. | The bridge invokes changeAction in a later turn. Cancellation is captured immediately when onChange returns synchronously, so a later preventDefault does not cancel the action; action code may observe intervening microtask side effects. |
| React DOM events and ref | NSH `Callback`/`JsHost` and `ElementRef` carry native values and node handles, not React SyntheticEvent/HTMLInputElement instances. | Shared cancellable events, immutable checked/indeterminate/name/value snapshots, native ref methods. DOM mutation, nativeEvent and DOM relatedTarget are not provided. |
| Arbitrary CSS width expressions | `crates/nsh-core/src/geometry/length.rs`, `DefiniteLength`, represents absolute lengths or percentages; its JS codec in `element/value.rs:352–382` accepts numbers and percentage strings. | Width sizes the whole field. Rust also supports NSH rem lengths. Arbitrary CSS expressions are unavailable. |

React StyleX, indicator registries, forced-colors CSS and
`CheckboxRowPressContext` cannot be imported as NSH mechanisms. Native styles,
adaptive colors and touch hit-slop are used. These are framework integration
differences, not proof that comparable features could never be added to NSH.
The bilingual catalog records the mapping; complete DOM/pixel equivalence is
not claimed.

## Validation

Rust regressions in `tests/checkbox.rs` cover actual disabled accessibility,
Tab order, native refs, hover reasons, tri-state values, cancellation, async
actions and recovery. `tests/checkbox-bridge.test.ts` covers positional JS
callbacks, shared event identity, Promise handling, concurrent actions and
focus snapshots. Native TSX and Rust fixtures share the same interaction flow.

```sh
cargo test --locked -p astryx-nsh --test checkbox
./scripts/nsh check examples
./scripts/nsh check tests
./scripts/nsh test tests/checkbox-bridge.test.ts
```

These headless checks do not establish browser form participation or physical
platform event behavior; those limits remain as described above.

## 中文说明

私有 `checkbox/change.rs` 模块统一管理激活保护、回调快照、取消判定与重叠
action 的生命周期；视图只请求激活并读取显示值和 busy。父级采纳乐观值后
允许再次激活，全部 action 完成后恢复到父级最新值。Rust/JS 回调适配仍负责
在同步返回时固定取消决定，桥接调度时机保持不变。

本实现使用固定且未修改的 NSH，不保留依赖补丁，也不通过清空 disabled
无障碍状态来伪装可聚焦。NSH 的 `ViewProps::focus_stop` 明确排除 disabled
节点，因此禁用 Checkbox 跳过 Tab，不能强制程序化聚焦；禁用原因仍由悬停
tooltip 和无障碍描述提供。测试已按这一真实限制调整。

固定的自定义视图 API 也不提供 HTML 复选框表单参与、约束校验，以及专用
required/read-only 无障碍字段。htmlName 用于事件快照；必填、可选和只读由
标签、描述及交互保护表达。JS 桥接调度、事件/ref 和宽度表达式的源码依据见
上表。原生及 JS 桥接回归分别验证上述可实现行为；它们不代表浏览器表单参与或
真实平台事件身份已实现。
