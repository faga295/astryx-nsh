import { mount, signal, View } from "nsh";
import { InputClearButton, Stack, Text, TextInput } from "astryx-nsh";

function App() {
  const query = signal("Design review");
  const cleared = signal(0);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={320}>
        <TextInput
          label="Search projects"
          hasClear
          value={query()}
          placeholder="Type to search"
          onChange={(next) => query.set(next)}
        />
        <Stack direction="horizontal" gap={2} vAlign="center">
          <InputClearButton
            label="Clear search results"
            onClick={() => {
              query.set("");
              cleared.set(cleared() + 1);
            }}
          />
          <Text>{`Clear activations: ${cleared()}`}</Text>
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
