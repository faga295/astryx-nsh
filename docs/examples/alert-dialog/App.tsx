import { mount, View } from "nsh";
import { AlertDialog, useImperativeAlertDialog } from "astryx-nsh";

function App() {
  const alert = useImperativeAlertDialog();

  const alertProps = {
    title: "Delete item?",
    description:
      "This action cannot be undone. The item and all its data will be permanently removed.",
    actionLabel: "Delete",
  } as const;

  return (
    <View class="p-6">
      <AlertDialog
        isOpen
        isInline
        onOpenChange={() => {}}
        {...alertProps}
        onAction={() =>
          alert.show({ ...alertProps, onAction: () => alert.hide() })
        }
      />
      {alert.element}
    </View>
  );
}

mount(App);
