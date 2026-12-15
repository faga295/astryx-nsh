import { mount, signal, View } from "nsh";
import { Button, Card, Stack, Text, createDragToSnapPoints } from "astryx-nsh";

interface TouchLike {
  changedTouches?: Array<{ pageX?: number; pageY?: number; timestamp?: number }>;
  touches?: Array<{ pageX?: number; pageY?: number; timestamp?: number }>;
  pageX?: number;
  pageY?: number;
  timestamp?: number;
}

function readPoint(event: TouchLike) {
  const touch = event.changedTouches?.[0] ?? event.touches?.[0] ?? event;
  return {
    x: touch.pageX ?? event.pageX ?? 0,
    y: touch.pageY ?? event.pageY ?? 0,
    time: touch.timestamp ?? event.timestamp ?? 0,
  };
}

function App() {
  const settled = signal("0");
  const drag = createDragToSnapPoints({
    axis: "y",
    snapPoints: [0, 55, 110],
    onSettle: (index) => settled.set(String(index)),
  });
  let startY = 0;
  let lastY = 0;
  let lastTime = 0;
  let velocity = 0;

  const onStart = (event: TouchLike) => {
    const point = readPoint(event);
    startY = point.y;
    lastY = point.y;
    lastTime = point.time;
    velocity = 0;
    drag.begin();
  };

  const onMove = (event: TouchLike) => {
    const point = readPoint(event);
    const dt = Math.max(1, point.time - lastTime);
    velocity = ((point.y - lastY) / dt) * 1000;
    lastY = point.y;
    lastTime = point.time;
    drag.moveTo(point.y - startY);
  };

  const onEnd = () => {
    drag.end(lastY - startY, velocity);
  };

  return (
    <View class="p-4">
      <Stack direction="vertical" gap={3} width={320}>
        <Text type="supporting" color="secondary">
          Drag the card vertically or use the snap-point buttons.
        </Text>
        <View
          style={{
            position: "relative",
            width: 300,
            height: 140,
            overflow: "hidden",
          }}
        >
          <View
            style={{ transform: [{ translateY: drag.value }] }}
            onTouchStart={onStart}
            onTouchMove={onMove}
            onTouchEnd={onEnd}
          >
            <Card padding={2} width={280}>
              <Stack direction="vertical" gap={1}>
                <Text type="body" weight="semibold">
                  Drag me
                </Text>
                <Text type="supporting" color="secondary">
                  Snap points 0 / 55 / 110
                </Text>
              </Stack>
            </Card>
          </View>
        </View>
        <Stack direction="horizontal" gap={2} wrap="wrap">
          <Button label="Settle 0" onClick={() => drag.settleTo(0)} />
          <Button label="Settle 1" onClick={() => drag.settleTo(1)} />
          <Button label="Settle 2" onClick={() => drag.settleTo(2)} />
        </Stack>
        <Text type="body">
          {`Settled on ${settled()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
