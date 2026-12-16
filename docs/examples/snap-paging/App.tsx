import { mount, signal, View } from "nsh";
import { Button, Card, Stack, Text, createSnapPaging } from "astryx-nsh";

interface TouchLike {
  changedTouches?: Array<{ pageX?: number; pageY?: number; timestamp?: number }>;
  touches?: Array<{ pageX?: number; pageY?: number; timestamp?: number }>;
  pageX?: number;
  pageY?: number;
  timestamp?: number;
}

function readPoint(event: TouchLike) {
  const touch = event.changedTouches?.[0] ?? event.touches?.[0] ?? event;
  const x = touch.pageX ?? event.pageX ?? 0;
  const time = touch.timestamp ?? event.timestamp ?? Date.now();
  return { x, time: time > 0 ? time : Date.now() };
}

const VIEWPORT = 336;
const CARD_WIDTH = 160;
const GAP = 12;
const CONTENT_WIDTH = 6 * CARD_WIDTH + 5 * GAP;
const CARDS = [
  { title: "Design", body: "Create wireframes and prototypes." },
  { title: "Develop", body: "Build components and pages." },
  { title: "Test", body: "Write tests and fix bugs." },
  { title: "Deploy", body: "Ship to production." },
  { title: "Monitor", body: "Track performance and errors." },
  { title: "Iterate", body: "Learn and improve." },
];

function App() {
  const page = signal(0);
  const pageCount = signal(3);
  const mode = signal<"view" | "item">("view");
  const settled = signal("Ready");

  const paging = createSnapPaging({
    pages: "view",
    itemCount: CARDS.length,
    itemWidth: CARD_WIDTH,
    gap: GAP,
    viewportWidth: VIEWPORT,
    onPageChange: (next) => {
      page.set(next);
      settled.set("Moving");
    },
    onSettle: (next) => {
      page.set(next);
      settled.set(`Settled on page ${next + 1}`);
    },
  });

  const refresh = () => {
    page.set(paging.currentPage);
    pageCount.set(paging.pageCount);
  };

  let startX = 0;
  let lastX = 0;
  let lastTime = 0;
  let velocity = 0;

  const onStart = (event: TouchLike) => {
    const point = readPoint(event);
    startX = point.x;
    lastX = point.x;
    lastTime = point.time;
    velocity = 0;
    settled.set("Dragging");
    paging.beginPan();
  };

  const onMove = (event: TouchLike) => {
    const point = readPoint(event);
    const dt = Math.max(1, point.time - lastTime);
    const fingerVelocity = ((point.x - lastX) / dt) * 1000;
    velocity = -fingerVelocity;
    lastX = point.x;
    lastTime = point.time;
    paging.panTo(point.x - startX);
  };

  const onEnd = () => {
    paging.endPan(velocity);
  };

  const onCancel = () => {
    paging.cancelPan();
    settled.set("Cancelled");
  };

  const previous = () => {
    paging.prev();
    refresh();
  };
  const next = () => {
    paging.next();
    refresh();
  };
  const reset = () => {
    paging.goToPage(0);
    refresh();
    settled.set("Reset to page 1");
  };
  const applyMode = (nextMode: "view" | "item") => {
    mode.set(nextMode);
    paging.setPages(nextMode);
    refresh();
    settled.set(nextMode === "view" ? "View paging" : "Item paging");
  };

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={380}>
        <Text type="supporting" color="secondary">
          Swipe the row or use the page buttons. Choose view or item paging.
        </Text>
        <View
          testID="snap-paging-viewport"
          style={{ position: "relative", width: VIEWPORT, height: 140, overflow: "hidden" }}
          onTouchStart={onStart}
          onTouchMove={onMove}
          onTouchEnd={onEnd}
          onTouchCancel={onCancel}
        >
          <View
            class="flex-row gap-3"
            style={{
              width: CONTENT_WIDTH,
              transform: [{ translateX: paging.x }],
            }}
          >
            {CARDS.map((card) => (
              <Card padding={3} width={CARD_WIDTH}>
                <Stack direction="vertical" gap={1}>
                  <Text type="body" weight="semibold">
                    {card.title}
                  </Text>
                  <Text type="supporting" color="secondary">
                    {card.body}
                  </Text>
                </Stack>
              </Card>
            ))}
          </View>
        </View>
        <Stack direction="horizontal" gap={2} wrap="wrap">
          <Button label="Previous page" onClick={previous} />
          <Button label="Next page" onClick={next} />
          <Button label="Reset" onClick={reset} />
          <Button label="View paging" onClick={() => applyMode("view")} />
          <Button label="Item paging" onClick={() => applyMode("item")} />
        </Stack>
        <Text type="body">
          {`Page ${page() + 1} of ${pageCount()} · ${settled()}`}
        </Text>
        <Text type="supporting" color="secondary">
          {`Mode: ${mode()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
