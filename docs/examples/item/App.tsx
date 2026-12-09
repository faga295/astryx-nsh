import { mount, View } from "nsh";
import { Item } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Item label="Item label" description="Supporting text" />
  </View>
));
