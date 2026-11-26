import { mount, signal, Text, View } from "nsh";
import {
  Button,
  Dialog,
  DialogHeader,
  useImperativeDialog,
  type DialogHeaderProps,
  type DialogProps,
} from "astryx-nsh";

type Assert<T extends true> = T;
export type DialogApiTypes = [
  Assert<{} extends Pick<DialogProps, "onOpenChange"> ? false : true>,
  Assert<"showCloseButton" extends keyof DialogHeaderProps ? false : true>,
  Assert<1.5 extends NonNullable<DialogProps["padding"]> ? true : false>,
  Assert<16 extends NonNullable<DialogProps["padding"]> ? false : true>,
];

function App() {
  const open = signal(false);
  const closeEnabled = signal(false);
  const closeRequests = signal(0);
  const imperative = useImperativeDialog({ padding: 4, accessibilityLabel: "Imperative" });

  function replaceContent() {
    imperative.show(<Text>Replacement content</Text>, { padding: 1.5 });
  }

  function launch() {
    imperative.show(
      <View>
        <Text>First content</Text>
        <Button label="Replace content" onClick={replaceContent} />
        <Button label="Hide from action" onClick={imperative.hide} />
      </View>,
      { header: <DialogHeader title="Imperative title" onOpenChange={imperative.hide} /> },
    );
  }

  return (
    <View class="flex-1 gap-4 p-6">
      <Button label="Open controlled" onClick={() => open.set(true)} />
      <Button label="Open imperative" onClick={launch} />
      <Text>{imperative.isOpen ? "Imperative open" : "Imperative closed"}</Text>
      <Text>Header requests: {closeRequests()}</Text>
      <Dialog
        isOpen={open()}
        onOpenChange={(next) => open.set(next)}
        padding={4}
        header={
          <DialogHeader
            title="Controlled title"
            onOpenChange={closeEnabled() ? () => closeRequests.update((value) => value + 1) : undefined}
          />
        }
      >
        <Button label="Toggle close control" onClick={() => closeEnabled.update((value) => !value)} />
      </Dialog>
      {imperative.element}
    </View>
  );
}

mount(App);
