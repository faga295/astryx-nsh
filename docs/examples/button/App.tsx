import { mount, View } from "nsh";
import {
  Button,
  Stack,
  ToastViewport,
  useImperativeAlertDialog,
  useToast,
} from "astryx-nsh";

function ButtonDemo() {
  const showToast = useToast();
  const confirm = useImperativeAlertDialog();

  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={3} vAlign="center" wrap="wrap">
        <Button
          label="Primary"
          variant="primary"
          onClick={() =>
            showToast({ body: "Demo: the primary action would run here" })
          }
        />
        <Button
          label="Secondary"
          variant="secondary"
          onClick={() =>
            showToast({ body: "Demo: the secondary action would run here" })
          }
        />
        <Button
          label="Ghost"
          variant="ghost"
          onClick={() =>
            showToast({ body: "Demo: the ghost action would run here" })
          }
        />
        <Button
          label="Destructive"
          variant="destructive"
          onClick={() =>
            confirm.show({
              title: "Run the destructive action?",
              description: "This demo won't change anything.",
              actionLabel: "Continue",
              onAction: () => {
                confirm.hide();
                showToast({
                  body: "Demo: the destructive action would run here",
                });
              },
            })
          }
        />
      </Stack>
      {confirm.element}
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <ButtonDemo />
    </ToastViewport>
  );
}

mount(App);
