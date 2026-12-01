import { cleanup, mount, Scroll, signal, Text, View } from "nsh";
import { Button, Markdown } from "astryx-nsh";

const source = [
  "# Workspace notes",
  "",
  "Read the [setup guide](https://example.com/setup) before running `nsh check`.",
  "",
  "- Check the **working tree**.",
  "- Review the *test results*.",
  "",
  "```sh",
  "nsh check docs/examples",
  "```",
].join("\n");

function App() {
  const href = signal("");
  const received = signal(0);
  const streaming = () => received() < source.length;
  let timer: ReturnType<typeof setTimeout>;

  function receive() {
    timer = setTimeout(() => {
      const size = 2 + Math.floor(Math.random() * 8);
      received.set(Math.min(source.length, received() + size));
      if (streaming()) receive();
    }, 30 + Math.random() * 60);
  }

  function play() {
    received.set(0);
    receive();
  }

  play();
  cleanup(() => clearTimeout(timer));

  return (
    <Scroll class="flex-1">
      <View class="min-w-0 gap-3 p-6">
        <Markdown
          density="compact"
          isStreaming={streaming()}
          onLinkClick={(destination) => { href.set(destination); return false; }}
        >
          {source.slice(0, received())}
        </Markdown>
        <Text>
          {streaming()
            ? `Received ${received()} of ${source.length} characters`
            : href() ? `Selected link: ${href()}` : "Select a link to inspect its destination."}
        </Text>
        <Button
          label="Replay stream"
          isDisabled={streaming()}
          onClick={play}
        />
      </View>
    </Scroll>
  );
}

mount(App);
