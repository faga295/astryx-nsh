import { colorScheme, mount, signal, View } from "nsh";
import { ResizeHandle, Text } from "astryx-nsh";

function App() {
  const width = signal(160);
  const paneColor = () => (colorScheme() === "dark" ? "#ffffff1a" : "#0000000f");

  return (
    <View class="p-6">
      <View class="flex-row" style={{ height: 140 }}>
        <View
          class="shrink-0 justify-center rounded-md px-3"
          style={{ width: width(), backgroundColor: paneColor() }}
        >
          <Text>{`Sidebar: ${Math.round(width())}px`}</Text>
        </View>
        <ResizeHandle
          label="Sidebar width"
          size={width()}
          minSize={100}
          maxSize={260}
          hasDivider
          onResize={({ size }) => width.set(size)}
        />
        <View
          class="flex-1 justify-center rounded-md px-3"
          style={{ backgroundColor: paneColor() }}
        >
          <Text>Workspace</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
