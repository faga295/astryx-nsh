import { mount, View } from "nsh";
import { Center, Heading, Stack, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Center axis="both" width="100%" height={240}>
      <Stack direction="vertical" gap={2} hAlign="center">
        <Heading level={4}>Centered content</Heading>
        <Text type="body" color="secondary">
          Horizontally and vertically aligned.
        </Text>
      </Stack>
    </Center>
  </View>
));
