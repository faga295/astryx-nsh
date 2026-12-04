import { mount, View } from "nsh";
import { InfoTip } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <InfoTip label="About retention" content="Reports are stored for 30 days." />
</View>);
