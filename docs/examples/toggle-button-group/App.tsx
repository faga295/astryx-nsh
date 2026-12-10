import { mount, signal, View } from "nsh";
import { Text, ToggleButton, ToggleButtonGroup, VStack } from "astryx-nsh";

function App() {
  const view = signal<string | null>("grid");
  const filters = signal<string[]>(["active"]);

  return (
    <View class="p-6">
      <VStack gap={4}>
        <VStack gap={1}>
          <Text type="label" color="secondary">
            Single select
          </Text>
          <ToggleButtonGroup
            label="View mode"
            value={view()}
            onChange={(next) => view.set(next as string | null)}
          >
            <ToggleButton value="list" label="List" />
            <ToggleButton value="grid" label="Grid" />
            <ToggleButton value="board" label="Board" />
          </ToggleButtonGroup>
        </VStack>
        <VStack gap={1}>
          <Text type="label" color="secondary">
            Multi select
          </Text>
          <ToggleButtonGroup
            type="multiple"
            label="Status filters"
            value={filters()}
            onChange={(next) => filters.set(next as string[])}
          >
            <ToggleButton value="active" label="Active" />
            <ToggleButton value="pending" label="Pending" />
            <ToggleButton value="closed" label="Closed" />
          </ToggleButtonGroup>
        </VStack>
      </VStack>
    </View>
  );
}

mount(App);
