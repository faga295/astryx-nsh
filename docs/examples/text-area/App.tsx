import { mount, signal, View } from "nsh";
import { TextArea } from "astryx-nsh";

function App() {
  const value = signal("Some notes");
  return (
    <View class="p-6">
      <TextArea
        label="Notes"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
