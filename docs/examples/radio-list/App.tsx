import { mount, signal } from "nsh";
import { RadioList, RadioListItem } from "astryx-nsh";

function App() {
  const delivery = signal("email");
  return <RadioList label="Delivery" value={delivery()} onChange={next => delivery.set(next)}>
    <RadioListItem label="Email" value="email" />
    <RadioListItem label="Text message" value="sms" />
  </RadioList>;
}
mount(App);
