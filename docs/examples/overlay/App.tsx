import { mount, Text, View } from "nsh";
import { AspectRatio, Button, Overlay } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <View class="overflow-hidden rounded-xl" style={{ width: 320 }}>
      <Overlay
        content={<Button label="Quick view" variant="secondary" size="sm" />}
      >
        <AspectRatio ratio={16 / 9}>
          <View
            class="size-full items-center justify-center"
            style={{ backgroundColor: "#1d4ed8" }}
          >
            <Text style={{ color: "#ffffff" }}>Media preview</Text>
          </View>
        </AspectRatio>
      </Overlay>
    </View>
  </View>
));
