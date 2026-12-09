import { mount, View } from "nsh";
import { Outline } from "astryx-nsh";

const items = [
  { id: "overview", label: "Overview", level: 2 },
  { id: "installation", label: "Installation", level: 2 },
  { id: "configuration", label: "Configuration", level: 3 },
  { id: "api-reference", label: "API reference", level: 2 },
];

mount(() => (
  <View class="p-6">
    <View style={{ width: 240 }}>
      <Outline items={items} />
    </View>
  </View>
));
