import { Input } from "nsh/base";
import { mount, signal, Text, View, type InputRef } from "nsh";
import { Field } from "astryx-nsh";

function App() {
  const name = signal("");
  const focused = signal(false);
  let control: InputRef | undefined;
  return (
    <View class="p-6">
      <Field
        label="Display name"
        inputID="display-name"
        description="Shown on your profile"
        isRequired
        labelTooltip="Use a name your teammates recognize"
        status={
          name() ? { type: "success", message: "Ready to save" } : undefined
        }
        onLabelPress={() => control?.focus()}
      >
        <Input
          ref={(node) => {
            control = node;
          }}
          nativeID="display-name"
          accessibilityLabel="Display name"
          accessibilityDescription="Shown on your profile"
          onFocus={() => focused.set(true)}
          onBlur={() => focused.set(false)}
          placeholder="Your name"
          class="h-8 rounded-lg border px-2"
          value={name()}
          onChange={(event) => name.set(event.value)}
        />
      </Field>
      <Text>{focused() ? "Editing display name" : "Profile"}</Text>
    </View>
  );
}
mount(App);
