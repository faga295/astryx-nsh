import { mount, View } from "nsh";
import { StatusDot } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <StatusDot label="Online" variant="success" />
  <StatusDot label="Connecting" variant="accent" isPulsing tooltip="Connecting" />
</View>);
