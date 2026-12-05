import { mount, Text, View } from "nsh";
import { AspectRatio } from "astryx-nsh";

mount(() => <View class="w-80 gap-3 p-6">
  <AspectRatio ratio={16 / 9} fit="center">
    <View class="size-full items-center justify-center rounded-lg bg-neutral-200">
      <Text>16:9</Text>
    </View>
  </AspectRatio>
</View>);
