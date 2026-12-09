import { mount, View } from "nsh";
import { ClickableCard, Heading, Text, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ClickableCard label="View product details" href="#" padding={4}>
      <VStack gap={1}>
        <Heading level={3}>Wireless Headphones</Heading>
        <Text type="body">
          Noise-cancelling over-ear headphones with 30-hour battery life.
        </Text>
      </VStack>
    </ClickableCard>
  </View>
));
