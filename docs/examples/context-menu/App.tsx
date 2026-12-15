import { mount, View } from "nsh";
import { Center, ContextMenu, Text } from "astryx-nsh";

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
      <View class="p-12 border-2 border-dashed border-neutral-400 dark:border-neutral-600 rounded-[10px]">
        <Center>
          <Text color="secondary">Long-press or right-click this area</Text>
        </Center>
      </View>
    </ContextMenu>
  </View>
));
