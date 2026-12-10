import { mount, signal, View } from "nsh";
import { TextInput } from "astryx-nsh";

function App() {
  const value = signal("");
  return (
    <View class="p-6">
      <View style={{ width: 300 }}>
        <TextInput
          label="Name"
          value={value()}
          onChange={(next) => value.set(next)}
          placeholder="Enter your name"
        />
      </View>
    </View>
  );
}

mount(App);
