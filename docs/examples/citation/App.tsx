import { mount, View } from "nsh";
import { Citation } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Citation number={1} source={{ title: "Annual report", url: "https://example.org/report" }} />
  <Citation variant="number" number={2} source={{ title: "Appendix" }} />
</View>);
