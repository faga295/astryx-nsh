import { mount, signal, View } from "nsh";
import { FileInput } from "astryx-nsh";

function App() {
  const value = signal<File | File[] | null>(null);
  return (
    <View class="p-6">
      <FileInput
        label="Upload file"
        width={350}
        value={value()}
        onChange={(next) => value.set(next)}
        placeholder="Drag files here or click to browse"
      />
    </View>
  );
}

mount(App);
