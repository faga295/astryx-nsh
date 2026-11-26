import { mount, Scroll, signal, Text, View, type InputRef } from "nsh";
import { Input } from "nsh/base";
import { Button } from "astryx-nsh";

function App() {
  let input: InputRef | undefined;
  const loading = signal(false);
  const inputFocused = signal(false);
  const value = signal("");
  const events = signal("等待操作");
  let sequence = 0;

  function note(message: string) {
    events.update((log) => `${log}\n${++sequence}. ${message}`);
  }

  function start(withHref: boolean) {
    sequence = 0;
    events.set(withHref ? "本次：带 href" : "本次：不带 href（对照）");
    value.set("");
    loading.set(true);
    note("已设置 isLoading = true");
    input?.focus();
    note("已调用 input.focus()");
    setTimeout(() => {
      loading.set(false);
      note("5 秒结束，已退出加载态");
    }, 5000);
  }

  return (
    <Scroll class="flex-1" contentClass="gap-4 p-6">
      <Text>Button 加载态焦点复现</Text>
      <Text>
        用 Tab 聚焦下方按钮，按 Enter 后直接输入 abc，不要再点击输入框。
        预期：输入框保持焦点并收到 abc。等 5 秒后可测试另一个按钮。
      </Text>
      <View class="gap-3">
        <Button
          label="测试：带 href"
          href="/focus-repro"
          variant="primary"
          isLoading={loading()}
          onClick={() => start(true)}
        />
        <Button
          label="对照：不带 href"
          isLoading={loading()}
          onClick={() => start(false)}
        />
      </View>
      <Input
        ref={(node) => { input = node; }}
        accessibilityLabel="目标输入框"
        placeholder="激活按钮后直接输入 abc"
        value={value()}
        onChange={(event) => {
          value.set(event.value);
          note(`收到输入：${event.value}`);
        }}
        onFocus={() => {
          inputFocused.set(true);
          note("输入框获得焦点");
        }}
        onBlur={() => {
          inputFocused.set(false);
          note("输入框失去焦点");
        }}
        class="h-10 rounded-lg border border-gray-400 px-3"
      />
      <Text>{`输入框焦点：${inputFocused() ? "有" : "无"}`}</Text>
      <Text>{events()}</Text>
    </Scroll>
  );
}

mount(App);
