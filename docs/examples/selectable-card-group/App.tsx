import { mount, signal, View } from "nsh";
import { Heading, SelectableCard, SelectableCardGroup, Stack, Text } from "astryx-nsh";

function App() {
  const plan = signal<string | null>("pro");
  const appearance = signal<string | null>("system");
  const addOns = signal<string[]>(["backups"]);

  return (
    <View class="p-4">
      <Stack direction="vertical" gap={4} width={640}>
        <SelectableCardGroup
          label="Plan"
          value={plan()}
          onChange={(next) => plan.set(next as string | null)}
        >
          <SelectableCard value="basic" label="Basic">
            <Stack direction="vertical" gap={1}>
              <Heading level={4}>Basic</Heading>
              <Text type="supporting" color="secondary">$9</Text>
            </Stack>
          </SelectableCard>
          <SelectableCard value="pro" label="Pro">
            <Stack direction="vertical" gap={1}>
              <Heading level={4}>Pro</Heading>
              <Text type="supporting" color="secondary">$19</Text>
            </Stack>
          </SelectableCard>
          <SelectableCard value="team" label="Team">
            <Stack direction="vertical" gap={1}>
              <Heading level={4}>Team</Heading>
              <Text type="supporting" color="secondary">$49</Text>
            </Stack>
          </SelectableCard>
        </SelectableCardGroup>

        <SelectableCardGroup
          label="Appearance"
          type="singleClearable"
          value={appearance()}
          onChange={(next) => appearance.set(next as string | null)}
        >
          <SelectableCard value="light" label="Light">
            <Text>Light appearance</Text>
          </SelectableCard>
          <SelectableCard value="dark" label="Dark">
            <Text>Dark appearance</Text>
          </SelectableCard>
        </SelectableCardGroup>

        <SelectableCardGroup
          label="Add-ons"
          type="multiple"
          value={addOns()}
          onChange={(next) => addOns.set(next as string[])}
        >
          <SelectableCard value="storage" label="Extra storage">
            <Text>100 GB more space</Text>
          </SelectableCard>
          <SelectableCard value="support" label="Priority support">
            <Text>Replies within an hour</Text>
          </SelectableCard>
          <SelectableCard value="backups" label="Daily backups">
            <Text>Kept for 30 days</Text>
          </SelectableCard>
        </SelectableCardGroup>
      </Stack>
    </View>
  );
}

mount(App);
