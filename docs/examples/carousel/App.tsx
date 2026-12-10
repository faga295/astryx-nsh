import { mount, View } from "nsh";
import { Card, Carousel, Heading, Stack, Text } from "astryx-nsh";

const ITEMS = [
  { title: "Design", body: "Create wireframes and prototypes." },
  { title: "Develop", body: "Build components and pages." },
  { title: "Test", body: "Write tests and fix bugs." },
  { title: "Deploy", body: "Ship to production." },
  { title: "Monitor", body: "Track performance and errors." },
] as const;

mount(() => (
  <View class="p-6">
    <View style={{ maxWidth: 500 }}>
      <Carousel gap={2} hasSnap hasButtons={false} label="Workflow steps">
        {ITEMS.map((item) => (
          <Card padding={3} width={200}>
            <Stack direction="vertical" gap={1}>
              <Heading level={5}>{item.title}</Heading>
              <Text type="supporting" color="secondary">
                {item.body}
              </Text>
            </Stack>
          </Card>
        ))}
      </Carousel>
    </View>
  </View>
));
