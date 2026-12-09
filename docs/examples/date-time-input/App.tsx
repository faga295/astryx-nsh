import { mount, signal, View } from "nsh";
import { DateTimeInput, Stack } from "astryx-nsh";

function App() {
  const dateTime = signal<string | undefined>(undefined);

  return (
    <View class="p-6">
      <Stack width="100%" maxWidth={400}>
        <DateTimeInput
          label="Meeting time"
          placeholder="Select a date"
          value={dateTime()}
          onChange={(next) => dateTime.set(next ?? undefined)}
          hasClear
        />
      </Stack>
    </View>
  );
}

mount(App);
