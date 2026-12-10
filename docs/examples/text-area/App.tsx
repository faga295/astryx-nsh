import { mount, signal, View } from "nsh";
import { TextArea } from "astryx-nsh";

function App() {
  const value = signal("");
  return (
    <View class="p-6">
      <View class="max-w-full" style={{ width: 400 }}>
        <TextArea
          label="Description"
          value={value()}
          onChange={(next) => value.set(next)}
          placeholder="Enter a description..."
        />
      </View>
    </View>
  );
}

mount(App);
