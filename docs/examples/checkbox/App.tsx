import { mount, signal, View } from "nsh";
import { CheckboxInput, Stack } from "astryx-nsh";

function App() {
  const notifications = signal(true);
  const marketing = signal(false);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={2}>
        <CheckboxInput
          label="Checked"
          value={notifications()}
          onChange={(checked) => notifications.set(checked)}
        />
        <CheckboxInput
          label="Unchecked"
          value={marketing()}
          onChange={(checked) => marketing.set(checked)}
        />
      </Stack>
    </View>
  );
}

mount(App);
