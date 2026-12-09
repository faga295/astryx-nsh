import { mount, View } from "nsh";
import { Card, Center, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <View class="self-start">
      <Card variant="muted" padding={0}>
        <Center width={240} height={120}>
          <Text type="body">Centered content</Text>
        </Center>
      </Card>
    </View>
  </View>
));
