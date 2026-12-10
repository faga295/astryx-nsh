import { mount, View } from "nsh";
import { Dialog, DialogHeader, Layout, LayoutContent, Text } from "astryx-nsh";

// Remove isInline for production — dialogs should be modal.
function App() {
  return (
    <View class="p-6">
      <Dialog isOpen isInline onOpenChange={() => {}}>
        <Layout
          header={<DialogHeader title="Modal Title" onOpenChange={() => {}} />}
          content={
            <LayoutContent>
              <Text type="body">Dialog content goes here.</Text>
            </LayoutContent>
          }
        />
      </Dialog>
    </View>
  );
}

mount(App);
