import { mount, View } from "nsh";
import { Code, Stack, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack direction="vertical" gap={3}>
      <Text type="body">
        Run <Code>npm install @astryxdesign/core</Code> to add the package.
      </Text>
      <Text type="body">
        Use the <Code>variant</Code> prop to switch between{" "}
        <Code>primary</Code>, <Code>secondary</Code>, and <Code>ghost</Code>{" "}
        styles.
      </Text>
    </Stack>
  </View>
));
