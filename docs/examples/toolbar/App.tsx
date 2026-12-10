import { mount, View } from "nsh";
import {
  Button,
  Card,
  Heading,
  Icon,
  Section,
  ToastViewport,
  Toolbar,
  useToast,
} from "astryx-nsh";

function ToolbarDemo() {
  const showToast = useToast();

  return (
    <View class="p-6">
      <Card width={600} maxWidth="100%">
        <Toolbar
          label="Document toolbar"
          dividers={["bottom"]}
          startContent={
            <Button
              label="Back"
              variant="ghost"
              icon={<Icon icon="chevronLeft" />}
              isIconOnly
              onClick={() =>
                showToast({
                  body: "Demo: the previous page would open here",
                })
              }
            />
          }
          centerContent={<Heading level={4}>Title</Heading>}
          endContent={
            <>
              <Button
                label="Discard"
                variant="secondary"
                onClick={() =>
                  showToast({
                    body: "Demo: your changes would be discarded here",
                  })
                }
              />
              <Button
                label="Save"
                variant="primary"
                onClick={() =>
                  showToast({
                    body: "Demo: your changes would be saved here",
                  })
                }
              />
            </>
          }
        />
        <Section />
      </Card>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <ToolbarDemo />
    </ToastViewport>
  );
}

mount(App);
