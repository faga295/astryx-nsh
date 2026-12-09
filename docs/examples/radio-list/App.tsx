import { mount, signal, View } from "nsh";
import { RadioList, RadioListItem } from "astryx-nsh";

function App() {
  const value = signal("email");
  return (
    <View class="p-6">
      <RadioList
        label="Notification preference"
        value={value()}
        onChange={(next) => value.set(next)}
      >
        <RadioListItem label="Email" value="email" />
        <RadioListItem label="SMS" value="sms" />
        <RadioListItem label="Push notification" value="push" />
      </RadioList>
    </View>
  );
}

mount(App);
