import { mount, signal, View } from "nsh";
import { TextInput } from "astryx-nsh";

function App() {
  const value = signal("Jordan");
  return (
    <View class="p-6">
      <TextInput
        label="Name"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
