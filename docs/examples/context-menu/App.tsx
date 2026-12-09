import { mount, View } from "nsh";
import { Card, ContextMenu, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ContextMenu
      items={[
        { label: "Edit" },
        { label: "Duplicate" },
        { type: "divider" },
        { label: "Delete" },
      ]}
    >
      <Card padding={6}>
        <Text color="secondary">Right-click this area</Text>
      </Card>
    </ContextMenu>
  </View>
));
