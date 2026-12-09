import { mount, View } from "nsh";
import { Button, MediaTheme, Text, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <MediaTheme mode="auto">
      <View
        class="rounded-xl p-4"
        style={{ maxWidth: 360, backgroundColor: "#18181b" }}
      >
        <VStack gap={2} hAlign="start">
          <Text type="body" weight="bold">
            Media overlay
          </Text>
          <Text type="supporting" color="secondary">
            Text and actions adapt to the dark media surface.
          </Text>
          <Button label="Watch now" variant="secondary" size="sm" />
        </VStack>
      </View>
    </MediaTheme>
  </View>
));
