import { Image, mount, View } from "nsh";
import {
  AspectRatio,
  Button,
  Overlay,
  Text,
  ToastViewport,
  useToast,
  VStack,
} from "astryx-nsh";

const LANDSCAPE_IMAGE =
  "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 520 292'%3E%3Cdefs%3E%3ClinearGradient id='sky' x1='0' y1='0' x2='0' y2='1'%3E%3Cstop offset='0%25' stop-color='%23dbeafe'/%3E%3Cstop offset='100%25' stop-color='%2393c5fd'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='520' height='292' fill='url(%23sky)'/%3E%3Ccircle cx='390' cy='76' r='34' fill='%23fef08a'/%3E%3Cpath d='M0 198 Q130 142 260 186 T520 174 L520 292 L0 292 Z' fill='%233b82f6'/%3E%3Cpath d='M0 232 Q160 196 320 226 T520 214 L520 292 L0 292 Z' fill='%231d4ed8'/%3E%3C/svg%3E";

function OverlayDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <View
        class="overflow-hidden"
        style={{ width: 520, maxWidth: "100%", borderRadius: 16 }}
      >
        <Overlay
          align="center"
          content={
            <VStack gap={2} hAlign="center">
              <Text
                type="supporting"
                weight="bold"
                color="inherit"
                justify="center"
              >
                Design system foundations
              </Text>
              <Button
                label="Open gallery"
                variant="secondary"
                size="sm"
                onClick={() =>
                  showToast({ body: "Demo: the gallery would open here" })
                }
              />
            </VStack>
          }
        >
          <AspectRatio ratio={16 / 9}>
            <Image
              src={LANDSCAPE_IMAGE}
              accessibilityLabel="Abstract landscape"
              style={{ width: "100%", height: "100%", objectFit: "cover" }}
            />
          </AspectRatio>
        </Overlay>
      </View>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <OverlayDemo />
    </ToastViewport>
  );
}

mount(App);
