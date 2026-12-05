import { mount, View } from "nsh";
import { ProgressBar } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <ProgressBar label="Upload" value={60} hasValueLabel marks={[{ value: 75, label: "Review threshold" }]} />
  <ProgressBar label="Connecting" isIndeterminate />
</View>);
