import { mount, signal, View } from "nsh";
import {
  Avatar,
  AvatarGroup,
  AvatarGroupOverflow,
  Button,
  ButtonGroup,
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

const SIZES: ReadonlyArray<{ value: "sm" | "md" | "lg"; label: string }> = [
  { value: "sm", label: "Small" },
  { value: "md", label: "Medium" },
  { value: "lg", label: "Large" },
];

function App() {
  const size = signal<"sm" | "md" | "lg">("lg");
  const expanded = signal(false);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={6}>
        <ButtonGroup label="Avatar size">
          {SIZES.map((item) => (
            <Button
              label={item.label}
              size="sm"
              variant={size() === item.value ? "primary" : "secondary"}
              onClick={() => size.set(item.value)}
            />
          ))}
        </ButtonGroup>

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
