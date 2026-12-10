import { colorScheme, mount, View } from "nsh";
import {
  Button,
  OverflowList,
  ToastViewport,
  useImperativeAlertDialog,
  useToast,
} from "astryx-nsh";

const destructive: Record<string, { verb: string; done: string }> = {
  Archive: { verb: "archive", done: "archived" },
  Delete: { verb: "delete", done: "deleted" },
};

const actions = ["Edit", "Duplicate", "Share", "Archive", "Delete"];

function OverflowListDemo() {
  const showToast = useToast();
  const confirm = useImperativeAlertDialog();

  const runAction = (action: string) => {
    const destructiveAction = destructive[action];
    if (destructiveAction == null) {
      showToast({ body: `Demo: ${action} would run here` });
      return;
    }
    confirm.show({
      title: `${action} this item?`,
      description: `This demo won't ${destructiveAction.verb} anything.`,
      actionLabel: action,
      onAction: () => {
        confirm.hide();
        showToast({
          body: `Demo: the item would be ${destructiveAction.done} here`,
        });
      },
    });
  };

  return (
    <View class="p-6">
      <View
        class="p-2"
        style={{
          maxWidth: 400,
          borderWidth: 1,
          borderStyle: "dashed",
          borderColor: colorScheme() === "dark" ? "#ffffff24" : "#0000001f",
        }}
      >
        <OverflowList
          gap={2}
          overflowRenderer={(overflowItems) => (
            <Button
              label={`+${overflowItems.length} more`}
              variant="ghost"
              size="sm"
              onClick={() =>
                showToast({
                  body: `Demo: the ${overflowItems.length} hidden ${overflowItems.length === 1 ? "action" : "actions"} would show here`,
                })
              }
            />
          )}
        >
          {actions.map((action) => (
            <Button
              label={action}
              size="sm"
              onClick={() => runAction(action)}
            />
          ))}
        </OverflowList>
        {confirm.element}
      </View>
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <OverflowListDemo />
    </ToastViewport>
  );
}

mount(App);
