import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput } from "astryx-nsh";

function App() {
  const enabled = signal(false);
  const allSelected = signal<boolean | "indeterminate">("indeterminate");
  const saved = signal(false);
  const failNext = signal(false);
  const attempts = signal(0);
  const cancelled = signal(0);
  const cancelledActions = signal(0);
  const actionState = signal("Ready to save");
  const focusState = signal("Not focused");
  return (
    <View class="flex-1 gap-3 p-6">
      <CheckboxInput
        label="Notifications"
        value={enabled()}
        onChange={(checked) => enabled.set(checked)}
        onFocus={() => focusState.set("Notifications focused")}
        onBlur={() => focusState.set("Notifications blurred")}
      />
      <Text>{enabled() ? "On" : "Off"}</Text>
      <Text>{focusState()}</Text>
      <CheckboxInput
        label="Select all files"
        size="sm"
        value={allSelected()}
        onChange={(checked) => allSelected.set(checked)}
      />
      <CheckboxInput label="Required by your organization" value isDisabled
        disabledMessage="Managed by your administrator" />
      <CheckboxInput label="Read-only preference" value isReadOnly />
      <CheckboxInput label="Loading preference" value={false} isLoading />
      <CheckboxInput label="Cancelled update" value={false}
        onChange={(_, event) => {
          event.preventDefault();
          cancelled.set(cancelled() + 1);
        }}
        changeAction={() => { cancelledActions.set(cancelledActions() + 1); }} />
      <Text>{`Cancelled: ${cancelled()}; actions: ${cancelledActions()}`}</Text>
      <CheckboxInput label="Save preference" htmlName="preference" value={saved()}
        width="100%" labelIcon={<Text>✓</Text>}
        description="The optimistic value is shown until saving finishes."
        onChange={(checked, event) => {
          actionState.set(`Requested ${checked}; field ${event.target.name}`);
        }}
        changeAction={async (checked, event) => {
          attempts.set(attempts() + 1);
          actionState.set(`Saving ${event.target.checked}; attempt ${attempts()}`);
          await new Promise<void>((resolve) => setTimeout(resolve, 1000));
          if (failNext()) {
            failNext.set(false);
            actionState.set("Save failed; try again");
            throw new Error("Example save failed");
          }
          saved.set(checked);
          actionState.set(checked ? "Preference saved: on" : "Preference saved: off");
        }} />
      <Text>{actionState()}</Text>
      <Button label="Fail next save" onClick={() => failNext.set(true)} />
      <CheckboxInput label="Hidden option" value isLabelHidden
        description="The label and description remain accessible."
        isOptional isRequired status={{ type: "success", message: "Selection confirmed" }} />
    </View>
  );
}

mount(App);
