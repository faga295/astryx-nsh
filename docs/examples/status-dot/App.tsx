import { mount, View } from "nsh";
import { StatusDot } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <StatusDot label="Online" variant="success" />
    </View>
  );
}

mount(App);
