import { Input } from "nsh/base";
import { mount, signal, View, type InputRef } from "nsh";
import { Field } from "astryx-nsh";

function App() {
  const email = signal("");
  let control: InputRef | undefined;
  return (
    <View class="p-6">
      <Field
        label="Email address"
        inputID="email-input"
        description="Use Field for controls that do not already provide field under the hood."
        descriptionID="email-help"
        onLabelPress={() => control?.focus()}
      >
        <Input
          ref={(node) => {
            control = node;
          }}
          nativeID="email-input"
          accessibilityLabel="Email address"
          accessibilityDescription="Use Field for controls that do not already provide field under the hood."
          placeholder="you@example.com"
          class="h-8 rounded-lg border px-2"
          value={email()}
          onChange={(event) => email.set(event.value)}
        />
      </Field>
    </View>
  );
}

mount(App);
