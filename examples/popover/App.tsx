import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput, Popover } from "astryx-nsh";

function App() {
  const open = signal(false);
  const includeArchived = signal(false);
  const refreshed = signal(0);

  const filtersButton = <Button label="Filters" />;

  return (
    <View class="flex-1 gap-4 p-6">
      <View class="flex-row gap-4">
        <Popover
          label="Project filters"
          isModal={false}
          isOpen={open()}
          onOpenChange={(next) => open.set(next)}
          content={<View class="gap-2">
            <CheckboxInput
              label="Include archived"
              value={includeArchived()}
              onChange={(checked) => includeArchived.set(checked)}
            />
            <Button label="Done" variant="primary" onClick={() => open.set(false)} />
          </View>}
        >
          {filtersButton}
        </Popover>
        <Button label="Refresh" onClick={() => refreshed.set(refreshed() + 1)} />
      </View>
      <Text>{includeArchived() ? "Showing all projects" : "Showing active projects"}</Text>
      <Text>{`Refreshes: ${refreshed()}`}</Text>
      <View class="flex-1" />
      <View class="w-full flex-row justify-end">
        <Popover label="View details" alignment="end" content={<Text>Projects are listed by last activity.</Text>}>
          {(triggerProps) => <Button {...triggerProps} label="Details" />}
        </Popover>
      </View>
    </View>
  );
}

mount(App);
