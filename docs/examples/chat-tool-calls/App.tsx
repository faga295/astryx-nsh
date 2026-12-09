import { mount, View } from "nsh";
import { ChatToolCalls } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ChatToolCalls
      calls={[
        {
          name: "read_file",
          status: "complete",
          target: "Button.tsx",
          duration: "120ms",
        },
        {
          name: "run_tests",
          status: "complete",
          target: "yarn test",
          duration: "1.2s",
          additions: 12,
          deletions: 3,
        },
      ]}
    />
  </View>
));
