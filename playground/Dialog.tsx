import { mount, signal, Text, View } from "nsh";
import { Button, Checkbox, Dialog, DialogHeader } from "astryx-nsh";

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
      <Button label="Settings" onClick={edit} />
      <Text>{saved() ? "Notifications on" : "Notifications off"}</Text>
      <Dialog
        isOpen={open()}
        padding={4}
        onOpenChange={(isOpen) => open.set(isOpen)}
        header={<DialogHeader title="Preferences" />}
      >
        <Checkbox
          label="Notifications"
          checked={draft()}
          onChange={({ checked }) => draft.set(checked)}
        />
        <Button label="Cancel" onClick={() => open.set(false)} />
        <Button label="Save" variant="primary" onClick={save} />
      </Dialog>
    </View>
  );
}

mount(App);
