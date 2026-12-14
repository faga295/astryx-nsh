import { mount, signal, View } from "nsh";
import {
  Badge,
  Button,
  Heading,
  Layout,
  LayoutContent,
  LayoutPanel,
  List,
  ListItem,
  Section,
  Text,
  VStack,
} from "astryx-nsh";

const SECTIONS = {
  overview: {
    title: "Overview",
    summary: "Logical start and end LayoutPanel regions frame the center content.",
    badge: "3 active",
  },
  releases: {
    title: "Releases",
    summary: "Track upcoming releases and inspect deployment readiness in the side panel.",
    badge: "v2.4",
  },
  members: {
    title: "Members",
    summary: "Review team roles and pending invitations without leaving the workspace.",
    badge: "12 members",
  },
} as const;

type SectionKey = keyof typeof SECTIONS;

function App() {
  const selected = signal<SectionKey>("overview");
  const wide = signal(false);
  const current = () => SECTIONS[selected()];

  return (
    <View class="p-6">
      <Section padding={4} height={280}>
        <Layout
          height="fill"
          start={
            <LayoutPanel
              width={150}
              hasDivider
              padding={3}
              label="Navigation"
            >
              <List>
                <ListItem
                  label="Overview"
                  isSelected={selected() === "overview"}
                  onClick={() => selected.set("overview")}
                />
                <ListItem
                  label="Releases"
                  isSelected={selected() === "releases"}
                  onClick={() => selected.set("releases")}
                />
                <ListItem
                  label="Members"
                  isSelected={selected() === "members"}
                  onClick={() => selected.set("members")}
                />
              </List>
            </LayoutPanel>
          }
          content={
            <LayoutContent padding={4}>
              <VStack gap={2}>
                <Heading level={4}>{current().title}</Heading>
                <Text type="body" color="secondary">
                  {current().summary}
                </Text>
              </VStack>
            </LayoutContent>
          }
          end={
            <LayoutPanel
              width={wide() ? 200 : 150}
              hasDivider
              padding={3}
              label="Details"
            >
              <VStack gap={3}>
                <Heading level={5}>Inspector</Heading>
                <Badge variant="info" label={current().badge} />
                <Text type="supporting" color="secondary">
                  {`Width: ${wide() ? 200 : 150}px`}
                </Text>
                <Button
                  label={wide() ? "Compact" : "Wider"}
                  size="sm"
                  variant="secondary"
                  onClick={() => wide.set(!wide())}
                />
              </VStack>
            </LayoutPanel>
          }
        />
      </Section>
    </View>
  );
}

mount(App);
