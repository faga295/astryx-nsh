import { mount, signal, View } from "nsh";
import {
  Avatar,
  AvatarStatusDot,
  Button,
  ButtonGroup,
  Icon,
  Stack,
  Text,
  type StatusDotVariant,
} from "astryx-nsh";

const STATUSES: ReadonlyArray<{ value: StatusDotVariant; label: string }> = [
  { value: "success", label: "Online" },
  { value: "warning", label: "Away" },
  { value: "error", label: "Busy" },
  { value: "neutral", label: "Offline" },
  { value: "accent", label: "Presenting" },
];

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
        <ButtonGroup label="Presence">
          {STATUSES.map((item) => (
            <Button
              label={item.label}
              size="sm"
              variant={status() === item.value ? "primary" : "secondary"}
              onClick={() => status.set(item.value)}
            />
          ))}
        </ButtonGroup>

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
            size="lg"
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
            size="lg"
            status={<AvatarStatusDot variant="warning" label="Away" />}
          />
          <Avatar
            name="Nam Tran"
            size="lg"
            status={<AvatarStatusDot variant="error" label="Do not disturb" />}
          />
          <Avatar
            name="Maya Patel"
            size="lg"
            status={<AvatarStatusDot variant="neutral" label="Offline" />}
          />
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
