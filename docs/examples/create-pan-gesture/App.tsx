import { mount, signal, View } from "nsh";
import { Button, Card, Stack, Text, createPanGesture } from "astryx-nsh";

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
  const offset = signal(0);
  const status = signal("idle");
  const velocity = signal(0);
  let base = 0;

  const pan = createPanGesture({
    axis: "x",
    onPan: ({ state, translation, velocity: v }) => {
      if (state === "began") {
        base = offset();
        status.set("began");
      } else if (state === "changed") {
        offset.set(base + translation.x);
        velocity.set(Math.round(v.x));
        status.set(`changed ${Math.round(translation.x)}px`);
      } else if (state === "ended") {
        offset.set(base + translation.x);
        velocity.set(Math.round(v.x));
        status.set(`ended ${Math.round(translation.x)}px`);
      } else if (state === "cancelled") {
        offset.set(base);
        velocity.set(0);
        status.set("cancelled");
      }
    },
  });

  let lastTime = 0;

  const onStart = (event: TouchLike) => {
    const point = readPoint(event);
    lastTime = point.time;
    pan.start(point.x, point.y, point.time);
  };

  const onMove = (event: TouchLike) => {
    const point = readPoint(event);
    lastTime = point.time;
    pan.moveTo(point.x, point.y, point.time);
  };

  const onEnd = (event: TouchLike) => {
    const point = readPoint(event);
    pan.end(point.time || lastTime);
  };

  const reset = () => {
    pan.cancel();
    offset.set(0);
    velocity.set(0);
    status.set("idle");
  };

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={380}>
        <Text type="supporting" color="secondary">
          Drag the card horizontally. Vertical drags are filtered by the x axis.
        </Text>
        <View
          style={{ position: "relative", width: 340, height: 150, overflow: "hidden" }}
        >
          <View
            style={{ transform: [{ translateX: offset() }] }}
            onTouchStart={onStart}
            onTouchMove={onMove}
            onTouchEnd={onEnd}
          >
            <Card padding={4} width={160}>
              <Stack direction="vertical" gap={1}>
                <Text type="body" weight="semibold">
                  Drag me sideways
                </Text>
                <Text type="supporting" color="secondary">
                  {`velocity ${velocity()} px/s`}
                </Text>
              </Stack>
            </Card>
          </View>
        </View>
        <Stack direction="horizontal" gap={2} vAlign="center">
          <Button label="Reset position" onClick={reset} />
          <Text type="body">
            {`State: ${status()}`}
          </Text>
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
