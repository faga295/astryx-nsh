import { mount, View } from "nsh";
import { Avatar, AvatarGroup, AvatarGroupOverflow } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <AvatarGroup size="lg">
      <Avatar name="Alex Daniels" />
      <Avatar name="Ann Smith" />
      <Avatar name="Carol Davis" />
      <AvatarGroupOverflow count={2} />
    </AvatarGroup>
  </View>
));
