import { mount, signal, View } from "nsh";
import { Button, Lightbox } from "astryx-nsh";

const sampleImage =
  "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 200'%3E%3Crect width='320' height='200' rx='16' fill='%23e8f2fc'/%3E%3Ccircle cx='252' cy='52' r='22' fill='%23f6d365'/%3E%3Cpath d='M0 132 Q80 112 160 132 T320 132 L320 200 L0 200 Z' fill='%234a90d9'/%3E%3Cpath d='M0 156 Q90 144 180 158 T320 154 L320 200 L0 200 Z' fill='%23e9d8a6'/%3E%3C/svg%3E";

function App() {
  const isOpen = signal(false);
  return (
    <View class="gap-3 p-6">
      <Button label="View image" onClick={() => isOpen.set(true)} />
      <Lightbox
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        media={{
          src: sampleImage,
          alt: "Coastal shoreline with ocean waves",
          caption:
            "A scenic coastline with waves rolling onto a sandy beach beneath a clear sky.",
        }}
      />
    </View>
  );
}

mount(App);
