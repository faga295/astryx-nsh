import { mount, View } from "nsh";
import { Text, VisuallyHidden } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Text>Build result</Text>
    <VisuallyHidden as="div">All checks passed</VisuallyHidden>
  </View>
));
