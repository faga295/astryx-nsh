import { mount, View } from "nsh";
import { Collapsible, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Collapsible trigger="Click to expand">
      <Text type="body">
        This content is revealed when the collapsible is expanded. It can contain any components.
      </Text>
    </Collapsible>
  </View>
));
