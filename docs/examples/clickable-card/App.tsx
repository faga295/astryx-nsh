import { mount, View } from "nsh";
import { ClickableCard, Heading, Stack, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ClickableCard label="Settings" href="#" width={320}>
      <Stack direction="vertical" gap={2}>
        <Heading level={4}>Settings</Heading>
        <Text type="body" color="secondary">
          Click anywhere on this card to navigate. Nested buttons and links work
          independently.
        </Text>
      </Stack>
    </ClickableCard>
  </View>
));
