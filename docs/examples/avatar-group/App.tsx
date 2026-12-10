import { mount, View } from "nsh";
import {
  Avatar,
  AvatarGroup,
  AvatarGroupOverflow,
  Stack,
  Text,
} from "astryx-nsh";

const USERS = [
  "Alex Daniels",
  "Ann Smith",
  "Carol Davis",
  "Gina Wilson",
  "Eve Park",
];

mount(() => (
  <View class="p-6">
    <Stack direction="vertical" gap={8}>
      <Stack direction="vertical" gap={3}>
        <Text type="supporting" color="secondary">
          Team members
        </Text>
        <AvatarGroup size="lg">
          {USERS.map((name) => (
            <Avatar name={name} />
          ))}
        </AvatarGroup>
      </Stack>
      <Stack direction="vertical" gap={3}>
        <Text type="supporting" color="secondary">
          With overflow
        </Text>
        <AvatarGroup size="lg">
          {USERS.slice(0, 3).map((name) => (
            <Avatar name={name} />
          ))}
          <AvatarGroupOverflow count={USERS.length - 3} />
        </AvatarGroup>
      </Stack>
    </Stack>
  </View>
));
