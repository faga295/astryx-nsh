import { mount, View } from "nsh";
import {
  Button,
  ButtonGroup,
  Icon,
  IconButton,
  Stack,
  ToastViewport,
  useToast,
} from "astryx-nsh";

function ButtonGroupDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={6} vAlign="center" wrap="wrap">
        <ButtonGroup label="Clipboard actions">
          <Button
            label="Copy"
            icon={<Icon icon="copy" />}
            onClick={() =>
              showToast({ body: "Demo: the selection would be copied here" })
            }
          />
          <Button
            label="Cut"
            icon={<Icon icon="edit" />}
            onClick={() =>
              showToast({ body: "Demo: the selection would be cut here" })
            }
          />
          <Button
            label="Paste"
            icon={<Icon icon="document" />}
            onClick={() =>
              showToast({ body: "Demo: the clipboard would be pasted here" })
            }
          />
        </ButtonGroup>
        <ButtonGroup label="Save options">
          <Button
            label="Save"
            variant="primary"
            onClick={() =>
              showToast({ body: "Demo: your changes would be saved here" })
            }
          />
          <IconButton
            label="Save options"
            variant="primary"
            icon={<Icon icon="chevronDown" color="inherit" />}
            onClick={() =>
              showToast({ body: "Demo: more ways to save would open here" })
            }
          />
        </ButtonGroup>
      </Stack>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <ButtonGroupDemo />
    </ToastViewport>
  );
}

mount(App);
