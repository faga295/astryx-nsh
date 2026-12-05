import { mount, signal, Text, View } from "nsh";
import { Button, MediaTheme, type MediaThemeMode } from "astryx-nsh";

const modes: Array<{ label: string; value: MediaThemeMode }> = [
  { label: "Dark", value: "dark" },
  { label: "Light", value: "light" },
  { label: "Off", value: "off" },
];

function App() {
  const mode = signal<MediaThemeMode>("dark");
  const clicks = signal(0);

  return (
    <View class="gap-4 p-6">
      <View class="flex-row gap-2">
        {modes.map((option) => (
          <Button
            label={option.label}
            variant={mode() === option.value ? "primary" : "secondary"}
            onClick={() => mode.set(option.value)}
          />
        ))}
      </View>
      <View
        class="rounded-xl border p-4"
        style={{
          backgroundColor:
            mode() === "dark"
              ? "#18181b"
              : mode() === "light"
                ? "#f4f4f5"
                : undefined,
        }}
      >
        <MediaTheme mode={mode()}>
          <View class="gap-3">
            <Text>{`Overlay controls (${mode()} mode)`}</Text>
            <View class="flex-row gap-2">
              <Button
                label={`Action (${clicks()})`}
                variant="primary"
                onClick={() => clicks.set(clicks() + 1)}
              />
              <Button label="Details" variant="secondary" />
            </View>
          </View>
        </MediaTheme>
      </View>
    </View>
  );
}

mount(App);
