import { mount, View } from "nsh";
import { Avatar, AvatarStatusDot, Stack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack direction="horizontal" gap={4} vAlign="center" wrap="wrap">
      <Avatar
        name="Ana Thomas"
        size="xl"
        status={<AvatarStatusDot variant="success" label="Online" />}
      />
      <Avatar name="Drew Young" size="xl" />
      <Avatar name="Jihoo Song" size="xl" />
      <Avatar
        name="Nam Tran"
        size="xl"
        status={<AvatarStatusDot variant="error" label="Busy" />}
      />
    </Stack>
  </View>
));
