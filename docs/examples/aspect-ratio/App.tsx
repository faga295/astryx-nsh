import { colorScheme, mount, View } from "nsh";
import { AspectRatio, Center, Text } from "astryx-nsh";

mount(() => (
  <View class="w-80 p-6">
    <AspectRatio ratio={16 / 9}>
      <View
        class="size-full rounded-lg"
        style={{
          backgroundColor: colorScheme() === "dark" ? "#262626" : "#e5e5e5",
        }}
      >
        <Center height="100%">
          <Text color="secondary">16:9</Text>
        </Center>
      </View>
    </AspectRatio>
  </View>
));
