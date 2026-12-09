import { mount, View } from "nsh";
import { Card, Heading, Text, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Card>
      <VStack gap={2}>
        <Heading level={3}>Card Title</Heading>
        <Text type="body">
          Card content goes here. This is a standard card with a heading and
          body text.
        </Text>
      </VStack>
    </Card>
  </View>
));
