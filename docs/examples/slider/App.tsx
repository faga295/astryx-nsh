import { mount, signal, View } from "nsh";
import { Slider } from "astryx-nsh";

function App() {
  const value = signal(50);
  return (
    <View class="p-6">
      <Slider
        label="Volume"
        value={value()}
        width={300}
        onChange={(next) => value.set(next as number)}
      />
    </View>
  );
}

mount(App);
