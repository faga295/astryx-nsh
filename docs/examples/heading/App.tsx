import { mount, View } from "nsh";
import { Heading } from "astryx-nsh";

function App() {
  return <View class="gap-2 p-6">
    <Heading level={1}>Workspace</Heading>
    <Heading level={2} type="display-3" accessibilityLevel={3}>Active sessions</Heading>
  </View>;
}
mount(App);
