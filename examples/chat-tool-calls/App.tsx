import { Scroll, Text, View, cleanup, mount, signal } from "nsh";
import { Input } from "nsh/base";
import { Button, ChatToolCalls, type ChatToolCallItem } from "astryx-nsh";

type Reply = "idle" | "pending" | "running" | "complete";

function App() {
  const chinese = signal(false);
  const words = (en: string, zh: string) => (chinese() ? zh : en);
  const draft = signal("");
  const sent = signal("");
  const reply = signal<Reply>("idle");
  const expanded = signal(false);
  const working = () => reply() === "pending" || reply() === "running";
  let timer: ReturnType<typeof setTimeout> | undefined;

  cleanup(() => {
    if (timer !== undefined) clearTimeout(timer);
  });

  function send() {
    const message = draft().trim();
    if (!message || working()) return;
    sent.set(message);
    draft.set("");
    reply.set("pending");
    timer = setTimeout(() => {
      reply.set("running");
      timer = setTimeout(() => {
        reply.set("complete");
        timer = undefined;
      }, 1000);
    }, 400);
  }

  function calls(): ChatToolCallItem[] {
    const pending = reply() === "pending";
    const complete = reply() === "complete";
    return [
      {
        key: "read",
        name: words("Read file", "读取文件"),
        target: "README.md",
        status: pending ? "pending" : "complete",
        duration: pending ? undefined : "80 ms",
        resultDetail: pending
          ? undefined
          : words("Found the local setup instructions.", "找到了本地安装说明。"),
      },
      {
        key: "preview",
        name: words("Load preview", "加载预览"),
        target: "docs/index.html",
        status: complete ? "error" : pending ? "pending" : "running",
        errorMessage: complete ? words("Preview unavailable", "预览不可用") : undefined,
        resultDetail: complete
          ? words("The preview server is offline.", "预览服务离线。")
          : undefined,
      },
    ];
  }

  return (
    <Scroll class="flex-1">
      <View class="gap-3 p-4">
        <Button
          label={words("中文", "English")}
          variant="ghost"
          onClick={() => chinese.set(!chinese())}
        />
        <View class="flex-row items-center gap-2">
          <Input
            accessibilityLabel={words("Message", "消息")}
            class="min-w-0 flex-1 rounded-md border border-input px-2 min-h-9"
            value={draft()}
            onChange={({ value }) => draft.set(value)}
            onSubmit={send}
          />
          <Button
            label={words("Send", "发送")}
            variant="primary"
            isDisabled={working()}
            onClick={send}
          />
        </View>
        {() => reply() !== "idle" && (
          <View class="min-w-0 gap-2">
            <Text>{words("You:", "你：")} {sent()}</Text>
            <Text>
              {reply() === "complete"
                ? words("Assistant: README reviewed. Preview unavailable.", "助手：已检查 README，预览不可用。")
                : words("Assistant: Checking the project…", "助手：正在检查项目…")}
            </Text>
            <ChatToolCalls
              calls={calls()}
              language={words("en", "zh")}
              isExpanded={expanded()}
              onExpandedChange={(isExpanded) => expanded.set(isExpanded)}
            />
          </View>
        )}
      </View>
    </Scroll>
  );
}

mount(App);
