import { mount, View } from "nsh";
import { Center, Markdown } from "astryx-nsh";

const content = [
  "# Markdown Demo",
  "",
  "Renders **markdown** with *design-system-consistent* styling.",
  "",
  "## Features",
  "",
  "- Headings mapped to the Astryx type scale",
  "- **Bold**, *italic*, and ~~strikethrough~~ text",
  "- [Links](https://example.com) with external detection",
  "",
  "> Block quote indented text",
].join("\n");

mount(() => (
  <View class="p-6">
    <Center width={400} maxWidth="100%">
      <Markdown>{content}</Markdown>
    </Center>
  </View>
));
