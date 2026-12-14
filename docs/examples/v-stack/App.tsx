import { mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Heading,
  SegmentedControl,
  SegmentedControlItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const align = signal<"start" | "center" | "end">("start");
  const enabled = signal(false);

  return (
    <View class="p-6">
      <VStack gap={4}>
        <SegmentedControl
          value={align()}
          onChange={(next) =>
            align.set(
              next === "center" || next === "end" ? next : "start",
            )
          }
          label="Horizontal alignment"
        >
          <SegmentedControlItem value="start" label="Start" />
          <SegmentedControlItem value="center" label="Center" />
          <SegmentedControlItem value="end" label="End" />
        </SegmentedControl>

        <Card width={360} maxWidth="100%">
          <VStack gap={3} hAlign={align()}>
            <Heading level={4}>Team updates</Heading>
            <Text type="body" color="secondary">
              Receive a weekly digest of active milestones and completed
              reviews.
            </Text>
            <Button
              label={enabled() ? "Digest enabled" : "Enable digest"}
              variant={enabled() ? "secondary" : "primary"}
              onClick={() => enabled.set(!enabled())}
            />
          </VStack>
        </Card>
      </VStack>
    </View>
  );
}

mount(App);
