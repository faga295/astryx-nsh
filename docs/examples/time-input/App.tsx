import { mount, signal, View } from "nsh";
import { Stack, TimeInput } from "astryx-nsh";

function App() {
  const time = signal<string | null>(null);
  return (
    <View class="p-6">
      <Stack direction="vertical" width="100%" maxWidth={400}>
        <TimeInput
          label="Time"
          placeholder="Select a time"
          value={time()}
          onChange={(next) => time.set(next)}
        />
      </Stack>
    </View>
  );
}

mount(App);
