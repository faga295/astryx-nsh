import { mount, View } from "nsh";
import { Avatar, AvatarStatusDot } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Avatar
      name="Ana Thomas"
      size="lg"
      status={<AvatarStatusDot variant="success" label="Online" />}
    />
  </View>
));
