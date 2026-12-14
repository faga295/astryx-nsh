import { mount, signal, View } from "nsh";
import {
  Icon,
  SegmentedControl,
  SegmentedControlItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const mode = signal("grid");
  const compactMode = signal("grid");

  return (
    <View class="p-6">
      <VStack gap={4}>
        <VStack gap={1}>
          <Text type="supporting" color="secondary">
            Labeled segments with icons and a disabled item
          </Text>
          <SegmentedControl
            label="Layout mode"
            value={mode()}
            onChange={(next) => mode.set(next)}
          >
            <SegmentedControlItem
              value="grid"
              label="Grid"
              icon={<Icon icon="grid" size="sm" />}
            />
            <SegmentedControlItem
              value="document"
              label="List"
              icon={<Icon icon="document" size="sm" />}
            />
            <SegmentedControlItem
              value="chart"
              label="Chart"
              icon={<Icon icon="chart" size="sm" />}
            />
            <SegmentedControlItem
              value="archive"
              label="Archive"
              icon={<Icon icon="archive" size="sm" />}
              isDisabled
            />
          </SegmentedControl>
        </VStack>
        <VStack gap={1}>
          <Text type="supporting" color="secondary">
            Icon-only segments using isLabelHidden (tooltip preserves label)
          </Text>
          <SegmentedControl
            label="Compact layout mode"
            value={compactMode()}
            onChange={(next) => compactMode.set(next)}
          >
            <SegmentedControlItem
              value="grid"
              label="Grid view"
              icon={<Icon icon="grid" size="sm" />}
              isLabelHidden
            />
            <SegmentedControlItem
              value="document"
              label="List view"
              icon={<Icon icon="document" size="sm" />}
              isLabelHidden
            />
            <SegmentedControlItem
              value="chart"
              label="Chart view"
              icon={<Icon icon="chart" size="sm" />}
              isLabelHidden
            />
          </SegmentedControl>
        </VStack>
      </VStack>
    </View>
  );
}

mount(App);
