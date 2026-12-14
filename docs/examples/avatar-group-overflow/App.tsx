import { mount, signal, View } from "nsh";
import {
  Avatar,
  AvatarGroup,
  AvatarGroupOverflow,
  Button,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  Text,
} from "astryx-nsh";

const MEMBERS = [
  "Alex Daniels",
  "Ann Smith",
  "Carol Davis",
  "Gina Wilson",
  "Eve Park",
  "Liam Chen",
];

function App() {
  const size = signal<"sm" | "md" | "lg">("lg");
  const expanded = signal(false);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={6}>
        <SegmentedControl
          label="Avatar size"
          value={size()}
          onChange={(next) => size.set(next as "sm" | "md" | "lg")}
        >
          <SegmentedControlItem value="sm" label="Small" />
          <SegmentedControlItem value="md" label="Medium" />
          <SegmentedControlItem value="lg" label="Large" />
        </SegmentedControl>

        <Stack direction="vertical" gap={2}>
          <Text type="supporting" color="secondary">
            Interactive overflow button
          </Text>
          <Stack direction="horizontal" gap={3} vAlign="center" wrap="wrap">
            <AvatarGroup size={size()}>
              {(expanded() ? MEMBERS : MEMBERS.slice(0, 3)).map((name) => (
                <Avatar name={name} />
              ))}
              {!expanded() && (
                <AvatarGroupOverflow
                  count={MEMBERS.length - 3}
                  onClick={() => expanded.set(true)}
                />
              )}
            </AvatarGroup>
            {expanded() && (
              <Button
                label="Collapse"
                size="sm"
                variant="ghost"
                onClick={() => expanded.set(false)}
              />
            )}
          </Stack>
        </Stack>

        <Stack direction="vertical" gap={2}>
          <Text type="supporting" color="secondary">
            Custom overflow label
          </Text>
          <AvatarGroup size={size()} shape="rounded">
            {MEMBERS.slice(0, 3).map((name) => (
              <Avatar name={name} />
            ))}
            <AvatarGroupOverflow count={12} label="12 more reviewers">
              <Text size="sm" weight="medium">
                12+
              </Text>
            </AvatarGroupOverflow>
          </AvatarGroup>
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
