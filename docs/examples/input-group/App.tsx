import { mount, signal, View } from "nsh";
import { InputGroup, InputGroupText, Stack, TextInput } from "astryx-nsh";

function App() {
  const price = signal("");
  const url = signal("");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width="100%" maxWidth={400}>
        <InputGroup label="Price">
          <InputGroupText>$</InputGroupText>
          <TextInput
            label="Amount"
            isLabelHidden
            value={price()}
            onChange={(next) => price.set(next)}
            placeholder="0.00"
          />
        </InputGroup>
        <InputGroup label="Website">
          <InputGroupText>https://</InputGroupText>
          <TextInput
            label="URL"
            isLabelHidden
            value={url()}
            onChange={(next) => url.set(next)}
            placeholder="example"
          />
          <InputGroupText>.com</InputGroupText>
        </InputGroup>
      </Stack>
    </View>
  );
}

mount(App);
