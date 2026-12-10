import { mount, View } from "nsh";
import { Card, Heading, Stack, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Card width={320}>
      <Stack direction="vertical" gap={2}>
        <Heading level={4}>Card title</Heading>
        <Text type="body" color="secondary">
          Cards group related content with a border and background. Use them for
          profiles, settings panels, or data summaries.
        </Text>
      </Stack>
    </Card>
  </View>
));
