import { mount, signal, Text, View } from "nsh";
import { Button, LayerProvider, useLayer, useLayerContext } from "astryx-nsh";

function LayerDemo() {
  const ctx = useLayerContext();
  const status = signal("Closed");
  const panel = useLayer({
    mode: "context",
    lightDismiss: true,
    onShow: () => status.set("Open"),
    onHide: () => status.set("Closed"),
  });

  return (
    <View class="gap-4 p-6">
      <View ref={panel.ref} class="flex-row gap-2">
        <Button
          label={panel.isOpen ? "Hide layer" : "Open layer"}
          variant="primary"
          onClick={() => (panel.isOpen ? panel.hide() : panel.show())}
        />
      </View>
      <Text>{`Layer: ${status()} · Toast: ${ctx?.toastConfig.position ?? "bottomEnd"}`}</Text>
      {panel.render(
        <View class="gap-2 rounded-lg border p-3">
          <Text>Anchored context layer</Text>
          <Button label="Close" onClick={() => panel.hide()} />
        </View>,
        {
          placement: "below",
          alignment: "start",
          offset: 8,
          role: "dialog",
          "aria-label": "Context layer",
        },
      )}
    </View>
  );
}

function App() {
  return (
    <LayerProvider
      toast={{ position: "topEnd", maxVisible: 3 }}
      inset={{ blockStart: 48 }}
    >
      <LayerDemo />
    </LayerProvider>
  );
}

mount(App);
