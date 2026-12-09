import { mount, View } from "nsh";
import { HStack, Icon, NavIcon } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <HStack gap={4} vAlign="center">
      <NavIcon icon={<Icon icon="search" />} />
      <NavIcon icon={<Icon icon="calendar" />} />
      <NavIcon icon={<Icon icon="wrench" />} />
    </HStack>
  </View>
));
