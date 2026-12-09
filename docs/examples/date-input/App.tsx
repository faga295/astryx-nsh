import { mount, signal, View } from "nsh";
import { DateInput, Stack } from "astryx-nsh";

function App() {
  const date = signal<string | undefined>(undefined);

  return (
    <View class="p-6">
      <Stack width="100%" maxWidth={400}>
        <DateInput
          label="Start date"
          placeholder="Select a date"
          value={date()}
          onChange={(next) => date.set(next ?? undefined)}
          hasClear
        />
      </Stack>
    </View>
  );
}

mount(App);
