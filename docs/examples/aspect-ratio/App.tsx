import { Image, mount, View } from "nsh";
import { AspectRatio, HStack, Text, VStack } from "astryx-nsh";

const PHOTO_DATA_URI =
  "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 640 420'%3E%3Cdefs%3E%3ClinearGradient id='sky' x1='0' y1='0' x2='0' y2='1'%3E%3Cstop offset='0%25' stop-color='%23bae6fd'/%3E%3Cstop offset='100%25' stop-color='%2338bdf8'/%3E%3C/linearGradient%3E%3ClinearGradient id='ridge' x1='0' y1='0' x2='0' y2='1'%3E%3Cstop offset='0%25' stop-color='%230284c7'/%3E%3Cstop offset='100%25' stop-color='%231e3a8a'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='640' height='420' fill='url(%23sky)'/%3E%3Ccircle cx='490' cy='96' r='44' fill='%23fef08a'/%3E%3Cpath d='M0 280 Q150 180 320 250 T640 220 L640 420 L0 420 Z' fill='%230ea5e9'/%3E%3Cpath d='M0 320 Q200 245 410 305 T640 285 L640 420 L0 420 Z' fill='url(%23ridge)'/%3E%3C/svg%3E";

const items = [
  { ratio: 1, width: 120, label: "1 : 1" },
  { ratio: 4 / 3, width: 160, label: "4 : 3" },
  { ratio: 16 / 9, width: 213, label: "16 : 9" },
] as const;

mount(() => (
  <View class="p-6">
    <HStack gap={4} vAlign="start" wrap="wrap">
      {items.map(({ ratio, width, label }) => (
        <VStack gap={2} hAlign="center">
          <View class="overflow-hidden rounded-xl" style={{ width }}>
            <AspectRatio ratio={ratio} fit="cover">
              <Image
                src={PHOTO_DATA_URI}
                accessibilityLabel={`Sample landscape ${label}`}
              />
            </AspectRatio>
          </View>
          <Text type="supporting" color="secondary">
            {label}
          </Text>
        </VStack>
      ))}
    </HStack>
  </View>
));
