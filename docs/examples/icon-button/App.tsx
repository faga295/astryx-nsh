import { mount, View } from "nsh";
import { Icon, IconButton, ToastViewport, useToast } from "astryx-nsh";

function IconButtonDemo() {
  const showToast = useToast();
  return (
    <View class="p-6">
      <IconButton
        label="Settings"
        icon={<Icon icon="wrench" color="inherit" />}
        onClick={() => showToast({ body: "Demo: settings would open here" })}
      />
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <IconButtonDemo />
    </ToastViewport>
  );
}

mount(App);
