import { mount, View } from "nsh";
import { Timer } from "astryx-nsh";

const started = Date.now() - 95_000;

mount(() => <View class="gap-2 p-6">
  <Timer startTime={started} format="elapsed" />
  <Timer startTime={started} format="clock" />
</View>);
