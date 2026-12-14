import { mount, signal, View } from "nsh";
import {
  Badge,
  Card,
  Icon,
  MetadataList,
  MetadataListItem,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  type MetadataLabelPosition,
} from "astryx-nsh";

function App() {
  const position = signal<MetadataLabelPosition>("start");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <SegmentedControl
          label="Label position"
          value={position()}
          onChange={(next) => position.set(next as MetadataLabelPosition)}
        >
          <SegmentedControlItem value="start" label="Start" />
          <SegmentedControlItem value="top" label="Top" />
        </SegmentedControl>

        <Card width={460} maxWidth="100%">
          <MetadataList
            columns="single"
            label={{ position: position(), width: 120 }}
            accessibilityLabel="Release metadata"
          >
            <MetadataListItem
              label="Service"
              icon={<Icon icon="code" size="sm" />}
            >
              checkout-api
            </MetadataListItem>
            <MetadataListItem
              label="Status"
              icon={<Icon icon="check" size="sm" />}
            >
              <Badge label="Healthy" variant="success" />
            </MetadataListItem>
            <MetadataListItem
              label="Owner"
              icon={<Icon icon="user" size="sm" />}
            >
              Ana Thomas
            </MetadataListItem>
            <MetadataListItem
              label="Updated"
              icon={<Icon icon="clock" size="sm" />}
            >
              2 minutes ago
            </MetadataListItem>
          </MetadataList>
        </Card>
      </Stack>
    </View>
  );
}

mount(App);
