import { mount, View } from "nsh";
import { Avatar, Button, Heading, HoverCard, Stack, Text } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <HoverCard
      placement="above"
      content={
        <Stack direction="vertical" gap={2} width={240}>
          <Stack direction="horizontal" gap={2} vAlign="center">
            <Avatar name="Jane Doe" size="lg" />
            <Stack direction="vertical" gap={0}>
              <Heading level={5}>Jane Doe</Heading>
              <Text type="supporting" color="secondary">
                Software Engineer
              </Text>
            </Stack>
          </Stack>
          <Text type="body" color="secondary">
            Building great products with great people.
          </Text>
        </Stack>
      }
    >
      <Button label="@janedoe" variant="ghost" />
    </HoverCard>
  </View>
));
