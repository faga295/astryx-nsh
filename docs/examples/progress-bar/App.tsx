import { mount, View } from "nsh";
import { ProgressBar } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ProgressBar label="Uploading files" value={60} />
  </View>
));
