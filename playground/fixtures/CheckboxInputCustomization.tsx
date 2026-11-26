import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput } from "astryx-nsh";

function App() {
  const value = signal(false);
  const loading = signal(false);
  const custom = signal(true);
  const focusEvents = signal<string[]>([]);
  const record = (event: string) => focusEvents.set([...focusEvents(), event]);

  return (
    <View class="flex-1 gap-4 p-6">
      <CheckboxInput
        label="Custom selection"
        value={value()}
        width="12rem"
        accessibilityDescription="Selection applies to this workspace."
        description="Choose a backup folder."
        status={{ type: "warning", message: "Some folders are unavailable." }}
        indicator={custom() ? (
          <View class="h-14 w-9 items-center justify-center rounded bg-neutral-300">
            <Text>{value() ? "Yes" : "No"}</Text>
          </View>
        ) : undefined}
        onFocus={() => record("focus")}
        onBlur={() => record("blur")}
        onChange={(checked) => value.set(checked)}
        isLoading={loading()}
      />
      <View class="w-[12rem]" testID="reference-width"><Text>Width reference</Text></View>
      <Button label="Toggle loading" onClick={() => loading.set(!loading())} />
      <Button label="Use default indicator" onClick={() => custom.set(false)} />
      <Text>{`Focus: ${focusEvents().join(", ")}`}</Text>
    </View>
  );
}

mount(App);
