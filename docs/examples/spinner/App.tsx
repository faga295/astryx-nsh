import { mount, View } from "nsh";
import { Spinner } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <Spinner size="lg" />
    </View>
  );
}

mount(App);
