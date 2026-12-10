import { mount, View } from "nsh";
import { Button, Toast, ToastViewport, useToast } from "astryx-nsh";

function ToastDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Toast
        type="info"
        body="Document saved successfully"
        endContent={
          <Button
            label="Show toast"
            variant="ghost"
            size="sm"
            onClick={() => showToast({ body: "Document saved successfully" })}
          />
        }
        isAutoHide={false}
        autoHideDuration={5000}
        isExiting={false}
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
