import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput } from "astryx-nsh";

function App() {
  const value = signal<boolean | "indeterminate">("indeterminate");
  const mode = signal<"accept" | "accept-early" | "hold" | "cancel" | "reject">("accept");
  const log = signal<string[]>([]);
  let finish: (() => void) | undefined;
  const record = (message: string) => log.set([...log(), message]);

  return (
    <View class="flex-1 gap-4 p-6">
      <CheckboxInput
        label="Update selection"
        value={value()}
        onChange={(checked, event) => {
          record(`change ${checked}`);
          if (mode() === "cancel") event.preventDefault();
          if (mode() === "accept-early") value.set(checked);
        }}
        changeAction={async (checked) => {
          record(`action ${checked}`);
          await new Promise<void>((resolve) => { finish = resolve; });
          if (mode() === "reject") throw new Error("Selection update failed");
          if (mode() === "accept") value.set(checked);
        }}
      />
      <Text>{`Events: ${log().join(", ")}`}</Text>
      <Button label="Finish action" onClick={() => finish?.()} />
      <Button label="Keep mixed" onClick={() => { value.set("indeterminate"); mode.set("hold"); }} />
      <Button label="Cancel action" onClick={() => mode.set("cancel")} />
      <Button label="Reject action" onClick={() => mode.set("reject")} />
      <Button label="Apply before saving" onClick={() => mode.set("accept-early")} />
      <CheckboxInput label="Unchanged selection" value="indeterminate" />
      <CheckboxInput label="Hidden selection" value={false} isLabelHidden description="Hidden help" />
      <CheckboxInput label="Loading selection" value="indeterminate" isLoading
        onChange={() => record("unexpected loading change")} />
      <CheckboxInput label="Read-only selection" value="indeterminate" isReadOnly
        onChange={() => record("unexpected read-only change")} />
      <CheckboxInput label="Invalid selection" value={false}
        status={{ type: "error", message: "Choose an option." }} isRequired />
    </View>
  );
}

mount(App);
