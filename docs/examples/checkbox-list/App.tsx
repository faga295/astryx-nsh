import { mount, signal, Text, View } from "nsh";
import {
  Badge,
  CheckboxList,
  CheckboxListItem,
  type CheckboxValue,
} from "astryx-nsh";

function App() {
  const selected = signal<string[]>(["email"]);
  const selectAll = signal<CheckboxValue>("indeterminate");

  return (
    <View class="w-96 gap-4 p-6">
      <CheckboxList
        label="Notification channels"
        description="Choose how you receive project updates."
        hasDividers
        value={selected()}
        onChange={(next) => selected.set(next)}
      >
        <CheckboxListItem
          label="Email"
          value="email"
          description="Daily summary at 9:00"
          endContent={<Badge label="Default" />}
        />
        <CheckboxListItem
          label="Push"
          value="push"
          description="Instant alerts on desktop and mobile"
        />
        <CheckboxListItem
          label="SMS"
          value="sms"
          description="Unavailable for this workspace plan"
          isDisabled
        />
      </CheckboxList>

      <Text>{`Selected: ${selected().length > 0 ? selected().join(", ") : "none"}`}</Text>

      <CheckboxList label="Standalone tri-state">
        <CheckboxListItem
          label="Select all alerts"
          description="Cycles indeterminate → checked → unchecked"
          isChecked={selectAll()}
          onCheck={(next) => selectAll.set(next)}
        />
      </CheckboxList>

      <Text>{`Standalone: ${String(selectAll())}`}</Text>
    </View>
  );
}

mount(App);
