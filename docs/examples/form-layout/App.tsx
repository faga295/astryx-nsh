import { mount, signal, View } from "nsh";
import { FormLayout, TextInput } from "astryx-nsh";

function App() {
  const first = signal("Priya");
  const last = signal("Sharma");
  const email = signal("priya.sharma@example.com");
  const city = signal("San Francisco");
  const state = signal("CA");
  const zip = signal("94105");

  return (
    <View class="p-6">
      <FormLayout>
        <FormLayout direction="horizontal">
          <TextInput
            label="First Name"
            value={first()}
            onChange={(next) => first.set(next)}
          />
          <TextInput
            label="Last Name"
            value={last()}
            onChange={(next) => last.set(next)}
          />
        </FormLayout>
        <TextInput
          label="Email"
          value={email()}
          onChange={(next) => email.set(next)}
        />
        <FormLayout direction="horizontal">
          <TextInput
            label="City"
            value={city()}
            onChange={(next) => city.set(next)}
          />
          <TextInput
            label="State"
            value={state()}
            onChange={(next) => state.set(next)}
          />
          <TextInput
            label="ZIP"
            value={zip()}
            onChange={(next) => zip.set(next)}
          />
        </FormLayout>
      </FormLayout>
    </View>
  );
}

mount(App);
