import { mount, View } from "nsh";
import { ChatToolCalls } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ChatToolCalls
      defaultIsExpanded
      calls={[
        {
          name: "bash",
          target: "git diff --stat",
          status: "complete",
          duration: "340ms",
        },
        {
          name: "read",
          target: "src/utils/formatDate.ts",
          status: "complete",
          duration: "45ms",
        },
        {
          name: "edit",
          target: "src/utils/formatDate.ts",
          status: "complete",
          duration: "120ms",
          additions: 12,
          deletions: 3,
        },
      ]}
    />
  </View>
));
