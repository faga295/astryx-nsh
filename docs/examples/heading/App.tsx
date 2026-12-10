import { mount, View } from "nsh";
import { Heading, VStack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <VStack gap={2} hAlign="start">
      <Heading level={1}>Heading Level 1</Heading>
      <Heading level={2}>Heading Level 2</Heading>
      <Heading level={3}>Heading Level 3</Heading>
      <Heading level={4}>Heading Level 4</Heading>
      <Heading level={5}>Heading Level 5</Heading>
      <Heading level={6}>Heading Level 6</Heading>
    </VStack>
  </View>
));
