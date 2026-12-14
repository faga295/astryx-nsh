import { mount, View } from "nsh";
import { Button, Layout, LayoutContent, LayoutPanel, Text } from "astryx-nsh/native";
import { AlertDialog, useImperativeAlertDialog } from "astryx-nsh/AlertDialog";
import { ResizeHandle, useResizable } from "astryx-nsh/ResizeHandle";

function App() {
  const sidebar = useResizable({
    defaultSize: 240,
    minSize: 160,
    maxSize: 360,
    collapsible: true,
    snaps: [200, 280],
  });
  const alert = useImperativeAlertDialog();

  return (
    <View style={{ width: 640, height: 320 }}>
      <Layout
        height="fill"
        start={
          <>
            <LayoutPanel resizable={sidebar.props} hasDivider={false}>
              <Text>Sidebar</Text>
            </LayoutPanel>
            <ResizeHandle
              direction="horizontal"
              hasDivider
              resizable={sidebar.props}
              label="Resize sidebar"
            />
          </>
        }
        content={
          <LayoutContent>
            <View class="gap-2">
              <Text>{`${Math.round(sidebar.size)}px wide`}</Text>
              {sidebar.isCollapsed ? (
                <Button
                  label="Expand sidebar"
                  size="sm"
                  onClick={() => sidebar.expand()}
                />
              ) : null}
              <Button
                label="Open alert"
                size="sm"
                onClick={() =>
                  alert.show({
                    title: "Delete item?",
                    description: "This action cannot be undone.",
                    actionLabel: "Delete",
                    onAction: () => alert.hide(),
                  })
                }
              />
            </View>
          </LayoutContent>
        }
      />
      <AlertDialog
        isOpen={false}
        title="Unused"
        description="Unused"
        actionLabel="Ok"
        onOpenChange={() => {}}
        onAction={() => {}}
      />
      {alert.element}
    </View>
  );
}

mount(App);
