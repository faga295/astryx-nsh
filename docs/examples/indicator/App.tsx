import { mount, View } from "nsh";
import {
  CheckboxIndicator,
  CheckIndicator,
  HStack,
  RadioIndicator,
} from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <HStack gap={3} align="center">
      <CheckboxIndicator state="checked" />
      <RadioIndicator state="checked" />
      <CheckIndicator state="checked" />
    </HStack>
  </View>
));
