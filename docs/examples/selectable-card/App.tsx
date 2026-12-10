import { mount, signal, View } from "nsh";
import { Heading, SelectableCard, Stack, Text } from "astryx-nsh";

const addOns = [
  {
    id: "storage",
    name: "Extra storage",
    price: "+$5/mo",
    desc: "100 GB more space",
  },
  {
    id: "support",
    name: "Priority support",
    price: "+$15/mo",
    desc: "Replies within an hour",
  },
  {
    id: "backups",
    name: "Daily backups",
    price: "+$10/mo",
    desc: "Kept for 30 days",
  },
];

function App() {
  const selected = signal(new Set(["backups"]));

  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={3}>
        {addOns.map((addOn) => (
          <SelectableCard
            label={addOn.name}
            isSelected={selected().has(addOn.id)}
            onChange={(isNow) => {
              const next = new Set(selected());
              if (isNow) {
                next.add(addOn.id);
              } else {
                next.delete(addOn.id);
              }
              selected.set(next);
            }}
            width={180}
          >
            <Stack direction="vertical" gap={1}>
              <Heading level={4}>{addOn.name}</Heading>
              <Text type="large" weight="bold">
                {addOn.price}
              </Text>
              <Text type="supporting" color="secondary">
                {addOn.desc}
              </Text>
            </Stack>
          </SelectableCard>
        ))}
      </Stack>
    </View>
  );
}

mount(App);
