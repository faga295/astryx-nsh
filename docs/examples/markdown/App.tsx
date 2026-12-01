import { mount, Scroll, signal, Text, View } from "nsh";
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
  const streaming = signal(false);
  return (
    <Scroll class="flex-1">
      <View class="min-w-0 gap-3 p-6">
        <Markdown
          density="compact"
          isStreaming={streaming()}
          onLinkClick={(destination) => { href.set(destination); return false; }}
        >
          {streaming() ? source + "\n\nReceiving **results" : source}
        </Markdown>
        <Text>{href() ? `Selected link: ${href()}` : "Select a link to inspect its destination."}</Text>
        <Button
          label={streaming() ? "Reset notes" : "Preview streaming"}
          onClick={() => streaming.set(!streaming())}
        />
      </View>
    </Scroll>
  );
}

mount(App);
