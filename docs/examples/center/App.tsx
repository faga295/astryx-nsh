import { mount, signal, Text, View } from "nsh";
import { Button, Center, type CenterAxis } from "astryx-nsh";

function App() {
  const axis = signal<CenterAxis>("both");

  return (
    <View class="w-80 gap-4 p-6">
      <View class="flex-row gap-2">
        <Button
          label="Both"
          variant={axis() === "both" ? "primary" : "secondary"}
          size="sm"
          onClick={() => axis.set("both")}
        />
        <Button
          label="Horizontal"
          variant={axis() === "horizontal" ? "primary" : "secondary"}
          size="sm"
          onClick={() => axis.set("horizontal")}
        />
        <Button
          label="Vertical"
          variant={axis() === "vertical" ? "primary" : "secondary"}
          size="sm"
          onClick={() => axis.set("vertical")}
        />
      </View>

      <View class="rounded-lg border border-neutral-300 bg-neutral-100">
        <Center axis={axis()} width={280} height={112} padding={2}>
          <View class="rounded-md bg-neutral-200 px-3 py-1.5">
            <Text>{`Axis: ${axis()}`}</Text>
          </View>
        </Center>
      </View>

      <View class="rounded-lg border border-neutral-300">
        <Center isInline paddingInline={3} paddingBlock={1.5}>
          <Text>Inline center</Text>
        </Center>
      </View>
    </View>
  );
}

mount(App);
