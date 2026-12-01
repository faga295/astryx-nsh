import { mount, View } from "nsh";
import { Icon } from "astryx-nsh";

function App() {
  return (
    <View class="flex-row items-center gap-3">
      <Icon icon="chevronDown" size="sm" />
      <Icon icon="calendar" label="Schedule" />
      <Icon icon="success" color="success" size="lg" label="Saved" />
    </View>
  );
}

mount(App);
