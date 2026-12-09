import { mount, signal, View } from "nsh";
import { Button, Toast } from "astryx-nsh";

function App() {
  const open = signal(false);
  return (
    <View class="gap-3 p-6">
      <Button label="Show toast" onClick={() => open.set(true)} />
      {open() && (
        <Toast
          type="info"
          body="Changes saved"
          isAutoHide
          autoHideDuration={5000}
          gestureDirection={1}
          onDismiss={() => open.set(false)}
        />
      )}
    </View>
  );
}

mount(App);
