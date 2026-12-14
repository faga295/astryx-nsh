import { mount, signal, View } from "nsh";
import {
  Avatar,
  AvatarStatusDot,
  Icon,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  Text,
  type StatusDotVariant,
} from "astryx-nsh";

const STATUS_LABELS: Record<string, string> = {
  success: "Online",
  warning: "Away",
  error: "Busy",
  neutral: "Offline",
  accent: "Presenting",
};

function App() {
  const status = signal<StatusDotVariant>("success");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={6}>
        <SegmentedControl
          label="Presence"
          value={status()}
          onChange={(next) => status.set(next as StatusDotVariant)}
        >
          <SegmentedControlItem value="success" label="Online" />
          <SegmentedControlItem value="warning" label="Away" />
          <SegmentedControlItem value="error" label="Busy" />
          <SegmentedControlItem value="neutral" label="Offline" />
          <SegmentedControlItem value="accent" label="Presenting" />
        </SegmentedControl>

        <Stack direction="horizontal" gap={4} vAlign="center" wrap="wrap">
          <Avatar
            name="Ana Thomas"
            size="lg"
            status={
              <AvatarStatusDot
                variant={status()}
                label={STATUS_LABELS[status()] ?? "Online"}
              />
            }
          />
          <Stack direction="vertical" gap={0.5}>
            <Text weight="semibold">Ana Thomas</Text>
            <Text type="supporting" color="secondary">
              {STATUS_LABELS[status()] ?? "Online"}
            </Text>
          </Stack>
        </Stack>

        <Stack direction="horizontal" gap={4} vAlign="center" wrap="wrap">
          <Avatar
            name="Drew Young"
            size="md"
            status={
              <AvatarStatusDot
                variant="success"
                label="Verified online"
                icon={<Icon icon="check" size="xsm" />}
              />
            }
          />
          <Avatar
            name="Jihoo Song"
            size="md"
            status={<AvatarStatusDot variant="warning" label="Away" />}
          />
          <Avatar
            name="Nam Tran"
            size="md"
            status={<AvatarStatusDot variant="error" label="Do not disturb" />}
          />
          <Avatar
            name="Maya Patel"
            size="md"
            status={<AvatarStatusDot variant="neutral" label="Offline" />}
          />
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
