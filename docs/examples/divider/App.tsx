import { mount, View } from "nsh";
import { Divider } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Divider label="Today" />
  <Divider variant="strong" />
</View>);
