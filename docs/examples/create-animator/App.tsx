import { mount, signal, View } from "nsh";
import { Button, Card, Stack, Text, createAnimator } from "astryx-nsh";

function App() {
  const animator = createAnimator();
  const status = signal("At rest");
  const snapshot = signal("x 0 · y 0 · scale 1 · rotate 0°");

  const refresh = () => {
    const now = animator.get();
    snapshot.set(
      `x ${Math.round(now.x)} · y ${Math.round(now.y)} · scale ${now.scale.toFixed(2)} · rotate ${Math.round(now.rotate)}°`,
    );
  };

  const animate = async () => {
    status.set("Springing");
    await animator.animate({ x: 92, scale: 1.16, rotate: 8 });
    status.set("Settled at target");
    refresh();
  };

  const returnHome = async () => {
    status.set("Returning");
    await animator.animate({ x: 0, y: 0, scale: 1, rotate: 0, opacity: 1 });
    status.set("At rest");
    refresh();
  };

  const fling = async () => {
    status.set("Coasting");
    await animator.decay({ x: 540 });
    status.set("Coast ended");
    refresh();
  };

  const shift = () => {
    animator.shift({ y: 8 });
    status.set("Shifted y +8");
    refresh();
  };

  const reset = () => {
    animator.stop();
    animator.set({ x: 0, y: 0, scale: 1, rotate: 0, opacity: 1 });
    status.set("At rest");
    refresh();
  };

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width={420}>
        <Card padding={5}>
          <View
              style={{
              opacity: animator.opacity,
              transform: [
                { translateX: animator.x },
                { translateY: animator.y },
                { rotate: animator.rotate },
                { scale: animator.scale },
              ],
            }}
          >
            <Card padding={3} width={160}>
              <Stack direction="vertical" gap={1}>
                <Text type="body" weight="semibold">
                  Animated card
                </Text>
                <Text type="supporting" color="secondary">
                  {status()}
                </Text>
              </Stack>
            </Card>
          </View>
        </Card>
        <Stack direction="horizontal" gap={2} wrap="wrap">
          <Button label="Animate" variant="primary" onClick={animate} />
          <Button label="Fling" onClick={fling} />
          <Button label="Return" onClick={returnHome} />
          <Button label="Shift" onClick={shift} />
          <Button label="Reset" onClick={reset} />
        </Stack>
        <Text type="supporting" color="secondary">
          {`Snapshot: ${snapshot()}`}
        </Text>
      </Stack>
    </View>
  );
}

mount(App);
