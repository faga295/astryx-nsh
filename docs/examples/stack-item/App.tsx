import { mount, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  Heading,
  HStack,
  StackItem,
  Text,
  VStack,
} from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Card width={440} maxWidth="100%">
      <HStack gap={3} vAlign="start">
        <Badge label="NEW" variant="info" />
        <StackItem size="fill">
          <VStack gap={1}>
            <Heading level={4}>Release notes</Heading>
            <Text type="body" color="secondary">
              StackItem with size="fill" expands into the remaining horizontal
              space while sibling items keep their intrinsic width.
            </Text>
          </VStack>
        </StackItem>
        <StackItem crossAlignSelf="end">
          <Button label="Review" size="sm" variant="secondary" />
        </StackItem>
      </HStack>
    </Card>
  </View>
));
