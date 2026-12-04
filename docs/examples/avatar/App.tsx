import { mount, View } from "nsh";
import { Avatar, AvatarStatusDot } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Avatar name="Jane Doe" status={<AvatarStatusDot label="Online" />} />
  <Avatar name="Project team" shape="rounded" size="lg" />
</View>);
