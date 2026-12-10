import { mount, View } from "nsh";
import { Button, Toast, ToastViewport, useToast } from "astryx-nsh";

function ToastDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Toast
        body="Changes saved"
        endContent={
          <Button
            label="Show toast"
            variant="ghost"
            size="sm"
            onClick={() => showToast({ body: "Changes saved" })}
          />
        }
        isAutoHide={false}
        autoHideDuration={5000}
        onDismiss={() => {}}
      />
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <ToastDemo />
    </ToastViewport>
  );
}

mount(App);
