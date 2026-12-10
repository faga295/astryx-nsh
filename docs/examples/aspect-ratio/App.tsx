import { colorScheme, mount, View } from "nsh";
import { AspectRatio, Center, HStack, Icon, Text, VStack } from "astryx-nsh";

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
          <View style={{ width }}>
            <AspectRatio ratio={ratio} fit="cover">
              <View
                class="size-full rounded-xl"
                style={{
                  backgroundColor:
                    colorScheme() === "dark" ? "#262626" : "#e5e5e5",
                }}
              >
                <Center height="100%">
                  <Icon icon="image" size="lg" color="secondary" />
                </Center>
              </View>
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
