import { mount, signal, View } from "nsh";
import {
  Button,
  Dialog,
  DialogHeader,
  Icon,
  Layout,
  LayoutContent,
  Text,
} from "astryx-nsh";

function App() {
  const open = signal(true);

  return (
    <View class="p-6">
      {open() ? (
        <Dialog
          isOpen
          isInline
          onOpenChange={(next) => open.set(next)}
        >
          <Layout
            header={
              <DialogHeader
                title="Publish release"
                subtitle="Review target environments before deploying."
                startContent={<Icon icon="rocket" color="accent" />}
                hasDivider
                onOpenChange={(next) => open.set(next)}
              />
            }
            content={
              <LayoutContent>
                <Text type="body">
                  All checks passed. Ready to deploy version 2.4.0 to production.
                </Text>
              </LayoutContent>
            }
          />
        </Dialog>
      ) : (
        <Button label="Reopen dialog" onClick={() => open.set(true)} />
      )}
    </View>
  );
}

mount(App);
