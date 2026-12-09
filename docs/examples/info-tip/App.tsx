import { mount, View } from "nsh";
import { HStack, InfoTip, Text, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <VStack gap={1}>
      <HStack gap={1} align="center">
        <Text type="label" color="secondary">
          Rolling average
        </Text>
        <InfoTip
          content="30-day rolling average, recomputed nightly."
          label="About this metric"
        />
      </HStack>
      <Text type="display-3">1,284</Text>
    </VStack>
  </View>
));
