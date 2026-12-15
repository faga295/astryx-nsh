import { mount, signal, View } from "nsh";
import { Button, Card, Stack, Text, createReorderable } from "astryx-nsh";

function App() {
  const order = signal(["alpha", "beta", "gamma", "delta"]);
  const status = signal("Ready");
  const lastMove = signal("No move committed");

  const reorderable = createReorderable({
    keys: order(),
    isReorderable: (key) => key !== "alpha",
    handle: { placement: "end", revealBehavior: "always" },
    onReorder: ({ key, to }) => {
      const label = String(key);
      const next = order().filter((item) => item !== label);
      const target = Math.max(0, Math.min(next.length, to));
      next.splice(target, 0, label);
      order.set(next);
      lastMove.set(`${label} → position ${target + 1}`);
    },
  });

  const sync = () => status.set(reorderable.status);

  const startBeta = () => {
    reorderable.start("beta");
    sync();
  };
  const startAlpha = () => {
    reorderable.start("alpha");
    sync();
  };
  const moveUp = () => {
    reorderable.moveUp();
    sync();
  };
  const moveDown = () => {
    reorderable.moveDown();
    sync();
  };
  const done = () => {
    reorderable.end();
    sync();
  };
  const dragBetaDown = () => {
    const items = order();
    const from = items.indexOf("beta");
    reorderable.beginDrag("beta");
    reorderable.dragTo(Math.min(items.length - 1, from + 1));
    reorderable.drop();
    sync();
  };
  const cancelBetaDrag = () => {
    reorderable.beginDrag("beta");
    reorderable.dragBy(1);
    reorderable.cancel();
    sync();
  };

  return (
    <View class="p-4">
      <Stack direction="vertical" gap={2} width={460}>
        <Text type="supporting" color="secondary">
          Start keyboard or pointer reorder mode. The first row is pinned.
        </Text>
        <Card padding={2}>
          <Stack direction="vertical" gap={0}>
            {order().map((key, index) => (
              <View
                class="flex-row items-center justify-between"
              >
                <Text type="body" weight={index === 0 ? "semibold" : "normal"}>
                  {`${index + 1}. ${key}`}
                </Text>
                <Text type="supporting" color="secondary">
                  {key === "alpha" ? "pinned" : "reorderable"}
                </Text>
              </View>
            ))}
          </Stack>
        </Card>
        <Text type="body">
          {`Order: ${order().join(", ")}`}
        </Text>
        <Text type="supporting" color="secondary">
          {`Last move: ${lastMove()}`}
        </Text>
        <Stack direction="horizontal" gap={2} wrap="wrap">
          <Button label="Reorder beta" onClick={startBeta} />
          <Button label="Reorder alpha" onClick={startAlpha} />
          <Button label="Move up" onClick={moveUp} />
          <Button label="Move down" onClick={moveDown} />
          <Button label="Done" onClick={done} />
        </Stack>
        <Stack direction="horizontal" gap={2} wrap="wrap">
          <Button label="Drag beta down" onClick={dragBetaDown} />
          <Button label="Cancel beta drag" onClick={cancelBetaDrag} />
        </Stack>
        <Text type="supporting" color="secondary">
          {`Status: ${status()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
