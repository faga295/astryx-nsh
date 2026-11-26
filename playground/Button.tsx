import { mount, Scroll, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";

const guidePath = "/guide";

function App() {
  const count = signal(0);
  const saving = signal(false);
  const saves = signal(0);
  const destination = signal("");
  const requests = signal(0);
  const requesting = signal(false);

  function save() {
    saving.set(true);
    saves.update((value) => value + 1);
    setTimeout(() => saving.set(false), 1800);
  }

  return (
    <Scroll class="flex-1" contentClass="gap-3 p-6">
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          variant="primary"
          label="Add"
          onClick={() => count.set(count() + 1)}
        />
        <Text>{`Count: ${count()}`}</Text>
        <Button variant="secondary" size="sm" label="Unavailable" isDisabled />
        <Button
          variant="ghost"
          label="More actions"
          tooltip="Show more actions"
          icon={<Text>⋯</Text>}
          isIconOnly
        />
        <Button variant="destructive" label="Delete" elevation="low" />
      </View>
      <View class="flex-row items-center gap-2">
        <Button
          label="Save"
          variant="primary"
          isLoading={saving()}
          onClick={save}
        />
        <Text>{`Saves: ${saves()}`}</Text>
      </View>
      <Button
        label="Archive three selected items"
        icon={<Text>↓</Text>}
        endContent={<Text>3</Text>}
      >
        <Text>Archive</Text>
      </Button>
      <View class="w-36">
        <Button
          label="Send invitations to all reviewers"
          size="lg"
          width="100%"
        />
      </View>
      <Button
        label="View documentation"
        href={guidePath}
        variant="ghost"
        onClick={() => destination.set(guidePath)}
      />
      <Text>{destination() ? `Open: ${destination()}` : ""}</Text>
      <View class="flex-row flex-wrap items-center gap-2">
        <Button
          label="Restart request"
          isLoading={requesting()}
          isInterruptible
          onClick={() => {
            requesting.set(true);
            requests.update((value) => value + 1);
          }}
        />
        <Button
          label="Finish request"
          isDisabled={!requesting()}
          onClick={() => requesting.set(false)}
        />
        <Text>{`Requests: ${requests()}`}</Text>
      </View>
    </Scroll>
  );
}

mount(App);
