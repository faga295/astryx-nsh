import { mount, View } from "nsh";
import { Citation } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Citation
      source={{ title: "Astryx Design", url: "https://example.com" }}
      number={1}
    />
  </View>
));
