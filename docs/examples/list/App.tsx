import { mount, View } from "nsh";
import { List, ListItem } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <List>
      <ListItem label="Notifications" description="Manage your alerts" />
      <ListItem label="Privacy" description="Control your data" />
      <ListItem label="Security" description="Password and 2FA" />
    </List>
  </View>
));
