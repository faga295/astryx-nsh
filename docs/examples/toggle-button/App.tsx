import { mount, signal, View } from "nsh";
import { ToggleButton } from "astryx-nsh";

function App() {
  const pressed = signal(false);
  return (
    <View class="p-6">
      <ToggleButton
        label="Bold"
        isPressed={pressed()}
        onPressedChange={(next) => pressed.set(next)}
      />
    </View>
  );
}

mount(App);
