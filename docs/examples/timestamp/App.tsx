import { mount, View } from "nsh";
import { Timestamp } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Timestamp value="2026-03-25T12:00:00Z" color="primary" />
  </View>
));
