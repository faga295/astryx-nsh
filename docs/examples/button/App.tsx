import { mount, signal, View } from "nsh";
import { Button, Text } from "astryx-nsh";

function App() {
  const clicks = signal(0);

  return (
    <View class="gap-3 p-6">
      <Button
        label="Click me"
        variant="primary"
        onClick={() => clicks.update((n) => n + 1)}
      />
      {clicks() > 0 && (
        <Text size="sm" color="secondary">
          {`Clicked ${clicks()} ${clicks() === 1 ? "time" : "times"}`}
        </Text>
      )}
    </View>
  );
}

mount(App);
