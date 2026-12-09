import { mount, signal, View } from "nsh";
import { CheckboxList, CheckboxListItem } from "astryx-nsh";

function App() {
  const value = signal<string[]>(["email"]);

  return (
    <View class="p-6">
      <CheckboxList
        label="Notification preferences"
        description="Choose how you would like to be notified"
        value={value()}
        onChange={(next) => value.set(next)}
        hasDividers
      >
        <CheckboxListItem
          label="Email"
          value="email"
          description="Weekly digest every Monday"
        />
        <CheckboxListItem
          label="Push notification"
          value="push"
          description="Instant alerts on your device"
        />
        <CheckboxListItem
          label="SMS"
          value="sms"
          description="Standard messaging rates apply"
        />
      </CheckboxList>
    </View>
  );
}

mount(App);
