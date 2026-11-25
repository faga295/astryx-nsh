import { mount, signal, View, Text } from "nsh";
import { Button } from "astryx-nsh";

function App() {
  const count = signal(0);
  return (
    <View class="flex-1 gap-4 p-6">
      <Button
        variant="primary"
        label="Add"
        onPress={() => count.set(count() + 1)}
      />
      <Text>{`Count: ${count()}`}</Text>
    </View>
  );
}

mount(App);
