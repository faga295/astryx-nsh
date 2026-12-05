import { mount, signal, View } from "nsh";
import { Slider } from "astryx-nsh";

function App() {
  const volume = signal(60);
  return <View class="w-80 gap-4 p-6">
    <Slider
      label="Volume"
      value={volume()}
      min={0}
      max={100}
      step={5}
      valueDisplay="text"
      onChange={v => volume.set(v as number)}
    />
  </View>;
}

mount(App);
