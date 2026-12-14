import { mount, signal, View } from "nsh";
import { Badge, Icon, RadioList, RadioListItem } from "astryx-nsh";

function App() {
  const delivery = signal("standard");

  return (
    <View class="p-6">
      <RadioList
        label="Delivery speed"
        width={360}
        value={delivery()}
        onChange={(next) => delivery.set(next)}
      >
        <RadioListItem
          label="Standard shipping"
          value="standard"
          description="Arrives in 3–5 business days"
          startContent={<Icon icon="box" size="sm" />}
          endContent={<Badge label="Free" variant="success" />}
          align="start"
        />
        <RadioListItem
          label="Express courier"
          value="express"
          description="Next-day delivery before 18:00"
          startContent={<Icon icon="rocket" size="sm" />}
          endContent={<Badge label="$12" variant="neutral" />}
          align="start"
        />
        <RadioListItem
          label="Same-day pickup"
          value="pickup"
          description="Unavailable for this warehouse"
          startContent={<Icon icon="clock" size="sm" />}
          isDisabled
          align="start"
        />
      </RadioList>
    </View>
  );
}

mount(App);
