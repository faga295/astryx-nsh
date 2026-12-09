import { mount, signal, View } from "nsh";
import { Button, ComplexSelector, VStack } from "astryx-nsh";

const choices = [
  "Apple · Crisp",
  "Apple · Juicy",
  "Pear · Tender",
  "Peach · Peak",
];

function App() {
  const value = signal("Apple · Juicy");

  return (
    <View class="p-6">
      <ComplexSelector
        label="Fruit blend"
        description="Choose a fruit and ripeness."
        value={value()}
        onChange={(next) => value.set(next)}
        triggerLabel={value()}
        width={280}
      >
        {(selected, onChange, close) => (
          <VStack gap={1}>
            {choices.map((choice) => (
              <Button
                label={choice}
                variant={selected === choice ? "primary" : "ghost"}
                onClick={() => {
                  onChange(choice);
                  close();
                }}
              />
            ))}
          </VStack>
        )}
      </ComplexSelector>
    </View>
  );
}

mount(App);
