import { mount, signal, View } from "nsh";
import { Button, ComplexSelector } from "astryx-nsh";

function App() {
  const color = signal("Accent");
  return <View class="w-72 p-6">
    <ComplexSelector
      label="Theme swatch"
      value={color()}
      triggerLabel={color()}
      onChange={next => color.set(next)}
    >
      {(value, onChange, close) => (
        <View class="gap-2">
          <Button label="Accent" onClick={() => { onChange("Accent"); close(); }} />
          <Button label="Success" onClick={() => { onChange("Success"); close(); }} />
          <Button label={`Current: ${value}`} variant="ghost" onClick={close} />
        </View>
      )}
    </ComplexSelector>
  </View>;
}

mount(App);
