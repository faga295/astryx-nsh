import { mount, signal, View } from "nsh";
import { AlertDialog, Button } from "astryx-nsh";

function App() {
  const open = signal(false);

  return (
    <View class="p-6">
      <Button
        label="Delete item"
        variant="destructive"
        onClick={() => open.set(true)}
      />
      <AlertDialog
        isOpen={open()}
        title="Delete item?"
        description="This action cannot be undone. The item and all its data will be permanently removed."
        actionLabel="Delete"
        onOpenChange={(next) => open.set(next)}
        onAction={() => open.set(false)}
      />
    </View>
  );
}

mount(App);
