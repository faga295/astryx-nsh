import { mount, View } from "nsh";
import { CommandPalette, createStaticSource } from "astryx-nsh";

const source = createStaticSource([
  { id: "home", label: "Home" },
  { id: "settings", label: "Settings" },
  { id: "profile", label: "Profile" },
  { id: "dashboard", label: "Dashboard" },
  { id: "help", label: "Help" },
]);

mount(() => (
  <View class="p-6">
    <CommandPalette
      isOpen
      isInline
      onOpenChange={() => {}}
      searchSource={source}
    />
  </View>
));
