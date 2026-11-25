import { mount, signal, Text, View } from "nsh";
import { Button, Checkbox, Dialog } from "astryx-nsh";

function App() {
  const open = signal(false);
  const saved = signal(false);
  const draft = signal(false);
  function edit() {
    draft.set(saved());
    open.set(true);
  }
  function save() {
    saved.set(draft());
    open.set(false);
  }
  return (
    <View class="flex-1 gap-4 p-6">
      <Button label="Settings" onPress={edit} />
      <Text>{saved() ? "Notifications on" : "Notifications off"}</Text>
      <Dialog
        title="Preferences"
        open={open()}
        onDismiss={() => open.set(false)}
      >
        <Checkbox
          label="Notifications"
          checked={draft()}
          onChange={({ checked }) => draft.set(checked)}
        />
        <Button label="Save" variant="primary" onPress={save} />
      </Dialog>
    </View>
  );
}

mount(App);
