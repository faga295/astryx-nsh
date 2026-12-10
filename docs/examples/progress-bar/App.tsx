import { mount, View } from "nsh";
import { ProgressBar } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ProgressBar value={60} label="Progress" style={{ width: 300 }} />
  </View>
));
