import { mount, signal, Text, View } from "nsh";
import { CheckboxInput } from "astryx-nsh";

function App() {
  const enabled = signal(false);
  const selected = signal<boolean | "indeterminate">("indeterminate");
  return (
    <View class="flex-1 gap-4 p-6">
      <CheckboxInput
        label="Notifications"
        value={enabled()}
        onChange={(checked) => enabled.set(checked)}
      />
      <Text>{enabled() ? "On" : "Off"}</Text>
      <CheckboxInput
        label="Select all files"
        size="sm"
        value={selected()}
        onChange={(checked) => selected.set(checked)}
      />
      <CheckboxInput
        label="Required by your organization"
        value
        isDisabled
        disabledMessage="Your administrator manages this preference."
      />
      <CheckboxInput
        label="Send a weekly summary"
        labelIcon={<Text class="text-sm">✉</Text>}
        description="One email every Friday."
        value
        isReadOnly
        width={250}
        status={{ type: "success", message: "Your email is verified." }}
      />
    </View>
  );
}

mount(App);
