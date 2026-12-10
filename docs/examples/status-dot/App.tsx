import { mount, View } from "nsh";
import { HStack, StatusDot } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <HStack gap={2} vAlign="center">
        <StatusDot variant="success" label="Positive" />
        <StatusDot variant="warning" label="Warning" />
        <StatusDot variant="error" label="Negative" />
        <StatusDot variant="accent" label="Info" />
        <StatusDot variant="neutral" label="Neutral" />
      </HStack>
    </View>
  );
}

mount(App);
