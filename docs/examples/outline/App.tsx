import { mount, View } from "nsh";
import { Outline, type OutlineItem } from "astryx-nsh";

const items: OutlineItem[] = [
  { id: "showcase-overview", label: "Overview", level: 2 },
  { id: "showcase-installation", label: "Installation", level: 2 },
  { id: "showcase-theming", label: "Theming", level: 2 },
  { id: "showcase-tokens", label: "Tokens", level: 3 },
  { id: "showcase-accessibility", label: "Accessibility", level: 2 },
];

mount(() => (
  <View class="p-6">
    <View style={{ width: 240 }}>
      <Outline items={items} activeId="showcase-theming" />
    </View>
  </View>
));
