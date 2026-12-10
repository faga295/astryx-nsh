import { mount, View } from "nsh";
import { Card, Center, ContextMenu, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ContextMenu
      presentation="adaptive"
      items={[
        { label: "Cut", onClick: () => {} },
        { label: "Copy", onClick: () => {} },
        { label: "Paste", onClick: () => {} },
      ]}
    >
      <Card padding={10}>
        <Center>
          <Text color="secondary">Long-press or right-click this area</Text>
        </Center>
      </Card>
    </ContextMenu>
  </View>
));
