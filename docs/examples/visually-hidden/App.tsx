import { mount, Text, View } from "nsh";
import { VisuallyHidden } from "astryx-nsh";

function App() {
  return <View class="p-6">
    <Text>Build result</Text>
    <VisuallyHidden testID="context" as="div">All checks passed</VisuallyHidden>
  </View>;
}
mount(App);
