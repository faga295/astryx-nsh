import { mount, View } from "nsh";
import { Kbd } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Kbd keys="mod+k" />
  </View>
));
