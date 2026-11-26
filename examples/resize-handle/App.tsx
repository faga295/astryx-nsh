import { colorScheme, mount, signal, Text, View } from "nsh";
import { ResizeHandle } from "astryx-nsh";

function App() {
  const width = signal(120);
  const height = signal(64);
  const paneColor = () => colorScheme() === "dark" ? "#ffffff1a" : "#0000000f";
  return (
    <View class="gap-4 p-4">
      <View class="flex-row" style={{ height: 80 }}>
        <View class="shrink-0 justify-center rounded-md px-2" style={{ width: width(), backgroundColor: paneColor() }}>
          <Text>Sidebar: {width()}</Text>
        </View>
        <ResizeHandle
          label="Sidebar width"
          size={width()}
          minSize={80}
          maxSize={180}
          hasDivider
          onResize={({ size }) => width.set(size)}
        />
        <View class="flex-1 justify-center rounded-md px-2" style={{ backgroundColor: paneColor() }}>
          <Text>Workspace</Text>
        </View>
      </View>
      <View style={{ height: 136 }}>
        <View class="flex-1 justify-center rounded-md px-2" style={{ backgroundColor: paneColor() }}>
          <Text>Editor</Text>
        </View>
        <ResizeHandle
          label="Console height"
          axis="vertical"
          isReversed
          size={height()}
          minSize={40}
          maxSize={96}
          isAlwaysVisible={false}
          hasDivider
          onResize={({ size }) => height.set(size)}
        />
        <View class="shrink-0 justify-center rounded-md px-2" style={{ height: height(), backgroundColor: paneColor() }}>
          <Text>Console: {height()}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
