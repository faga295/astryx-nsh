import { mount, signal, Text, View } from "nsh";
import { AlertDialog, Button } from "astryx-nsh";

function App() {
  const open = signal(false);
  const status = signal("Active");

  function requestDelete() {
    status.set("Pending confirmation");
    open.set(true);
  }

  function handleOpenChange(next: boolean) {
    open.set(next);
    if (!next && status() === "Pending confirmation") {
      status.set("Cancelled");
    }
  }

  function confirmDelete() {
    status.set("Project deleted");
    open.set(false);
  }

  return (
    <View class="gap-4 p-6">
      <View class="flex-row gap-2">
        <Button
          label="Delete project"
          variant="destructive"
          onClick={requestDelete}
        />
        <Button label="Reset" onClick={() => status.set("Active")} />
      </View>
      <Text>{"Status: " + status()}</Text>
      <AlertDialog
        isOpen={open()}
        title="Delete project?"
        description="This permanently removes the project and its deployments."
        actionLabel="Delete"
        cancelLabel="Cancel"
        actionVariant="destructive"
        onOpenChange={handleOpenChange}
        onAction={confirmDelete}
      />
    </View>
  );
}

mount(App);
