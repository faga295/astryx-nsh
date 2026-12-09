import { mount, View } from "nsh";
import { Card, Stack } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={2}>
        <Card padding={3}>Item 1</Card>
        <Card padding={3}>Item 2</Card>
        <Card padding={3}>Item 3</Card>
      </Stack>
    </View>
  );
}

mount(App);
