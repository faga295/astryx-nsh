import { mount, signal, View } from "nsh";
import { InputGroup, InputGroupText, TextInput } from "astryx-nsh";

function App() {
  const url = signal("");
  return (
    <View class="p-6">
      <InputGroup label="Website" width={400}>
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
    </View>
  );
}

mount(App);
