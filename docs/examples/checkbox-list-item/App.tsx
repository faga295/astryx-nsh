import { mount, signal, View } from "nsh";
import {
  Badge,
  CheckboxList,
  CheckboxListItem,
  Stack,
  type CheckboxValue,
} from "astryx-nsh";

const ALL_CHANNELS = ["email", "push"];

function App() {
  const selected = signal<string[]>(["email"]);

  const selectAllState = (): CheckboxValue => {
    const count = selected().length;
    if (count === 0) return false;
    if (count === ALL_CHANNELS.length) return true;
    return "indeterminate";
  };

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={3} width={360}>
        <CheckboxListItem
          label="Select all active channels"
          description="Standalone tri-state row controlling the list below"
          isChecked={selectAllState()}
          onCheck={(checked) => selected.set(checked ? [...ALL_CHANNELS] : [])}
          endContent={
            <Badge
              label={`${selected().length}/${ALL_CHANNELS.length}`}
              variant="neutral"
            />
          }
        />
        <CheckboxList
          label="Notification channels"
          value={selected()}
          onChange={(next) => selected.set(next)}
          hasDividers
        >
          <CheckboxListItem
            label="Email digest"
            value="email"
            description="Summary sent every Monday morning"
            endContent={<Badge label="Recommended" variant="info" />}
            align="start"
          />
          <CheckboxListItem
            label="Push alerts"
            value="push"
            description="Real-time updates for mentions and replies"
          />
          <CheckboxListItem
            label="SMS fallback"
            value="sms"
            description="Requires a verified phone number"
            isDisabled
          />
        </CheckboxList>
      </Stack>
    </View>
  );
}

mount(App);
