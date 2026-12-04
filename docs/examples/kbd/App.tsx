import { mount, View } from "nsh";
import { Kbd } from "astryx-nsh";

mount(() => <View class="gap-2 p-6">
  <Kbd keys="mod+k" />
  <Kbd keys="shift+return" />
  <Kbd keys="mod+plus" />
</View>);
