import { mount, View } from "nsh";
import { Markdown } from "astryx-nsh";

const content = [
  "## Getting Started",
  "",
  "Install the package:",
  "",
  "```bash",
  "npm install @astryxdesign/core",
  "```",
  "",
  "Then import and use any component:",
  "",
  "```tsx",
  "import {Button} from '@astryxdesign/core/Button';",
  "```",
  "",
  "**Bold**, *italic*, and `inline code` all work.",
].join("\n");

mount(() => (
  <View class="p-6">
    <Markdown>{content}</Markdown>
  </View>
));
