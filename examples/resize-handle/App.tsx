import { colorScheme, mount, signal, Text, View } from "nsh";
import { ResizeHandle } from "astryx-nsh";

function App() {
  const width = signal(120);
  let widthAtStart = 120;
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
          resizable={{
            _isResizableProps: true,
            _size: width(), _isCollapsed: false,
            _minSizePx: 80, _maxSizePx: 180, _snaps: [],
            _collapsedSize: 0, _collapsible: false,
            _onResizeStart: () => { widthAtStart = width(); },
            _onResizeMove: (delta) => width.set(Math.max(80, Math.min(180, widthAtStart + delta))),
            _onResizeEnd: () => {},
          }}
          hasDivider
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
          direction="vertical"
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
