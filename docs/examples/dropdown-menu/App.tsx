import { mount, View } from "nsh";
import { DropdownMenu } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <DropdownMenu
      button={{ label: "Actions" }}
      presentation="popover"
      items={[
        { label: "Edit project", icon: "wrench" },
        { label: "Duplicate project", icon: "copy" },
        { label: "Share project", icon: "externalLink" },
        { label: "Archive project", icon: "stop" },
      ]}
    />
  </View>
));
