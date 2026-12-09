import { mount, View } from "nsh";
import { Timestamp } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Timestamp value="2026-02-19T17:00:00Z" />
  </View>
));
