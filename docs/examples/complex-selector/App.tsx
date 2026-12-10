import { mount, signal, View } from "nsh";
import { Button, ComplexSelector, HStack, Text, VStack } from "astryx-nsh";

type Fruit = "Apple" | "Pear" | "Peach" | "Plum";
type Ripeness = "Crisp" | "Tender" | "Juicy" | "Peak";

interface FruitValue {
  fruit: Fruit;
  ripeness: Ripeness;
}

const fruits: Array<{ id: Fruit; emoji: string; description: string }> = [
  { id: "Apple", emoji: "🍎", description: "Bright and balanced" },
  { id: "Pear", emoji: "🍐", description: "Soft floral sweetness" },
  { id: "Peach", emoji: "🍑", description: "Round summer flavor" },
  { id: "Plum", emoji: "🟣", description: "Jammy and tart" },
];

const ripenessLevels: Array<{
  id: Ripeness;
  shortLabel: string;
  description: string;
}> = [
  { id: "Crisp", shortLabel: "C", description: "Snappy bite" },
  { id: "Tender", shortLabel: "T", description: "Easy bite" },
  { id: "Juicy", shortLabel: "J", description: "Full juice" },
  { id: "Peak", shortLabel: "P", description: "Most intense" },
];

function App() {
  const value = signal<FruitValue>({ fruit: "Apple", ripeness: "Juicy" });

  return (
    <View class="p-6">
      <ComplexSelector<FruitValue>
        label="Fruit blend"
        description="Choose a fruit and ripeness in one control. Arrow keys move across the grid."
        value={value()}
        onChange={(next) => value.set(next)}
        triggerLabel={`${value().fruit} · ${value().ripeness}`}
        width={280}
      >
        {(selected, onChange, close) => (
          <VStack gap={1}>
            {fruits.map((fruit) => (
              <HStack gap={2} vAlign="center">
                <HStack gap={2} vAlign="center" width={160}>
                  <Text type="large">{fruit.emoji}</Text>
                  <VStack>
                    <Text type="body">{fruit.id}</Text>
                    <Text type="supporting" color="secondary">
                      {fruit.description}
                    </Text>
                  </VStack>
                </HStack>
                <HStack gap={1}>
                  {ripenessLevels.map((level) => {
                    const isSelected =
                      selected.fruit === fruit.id &&
                      selected.ripeness === level.id;
                    return (
                      <Button
                        label={level.shortLabel}
                        size="sm"
                        variant={isSelected ? "primary" : "secondary"}
                        onClick={() => {
                          onChange({ fruit: fruit.id, ripeness: level.id });
                          close();
                        }}
                      />
                    );
                  })}
                </HStack>
              </HStack>
            ))}
          </VStack>
        )}
      </ComplexSelector>
    </View>
  );
}

mount(App);
