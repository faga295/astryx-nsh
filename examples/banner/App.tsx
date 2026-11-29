import { mount, Scroll, signal, Text, View, type ViewRef } from "nsh";
import { Banner, Button } from "astryx-nsh";

function App() {
  const visible = signal(true);
  const reviewing = signal(false);
  const detailsOpen = signal(false);
  const toggleLabel = () => visible() ? "Hide maintenance notice" : "Show maintenance notice";
  let noticeToggle: ViewRef | undefined;

  return (
    <Scroll class="flex-1">
      <View class="gap-4 p-4">
        <View
          ref={(node) => { noticeToggle = node; }}
          role="button"
          accessibilityLabel={toggleLabel()}
          focusable
          class="self-start rounded-lg border border-current px-3 py-2 focus-visible:outline-2"
          onPress={() => visible.set(!visible())}
        >
          <Text>{toggleLabel()}</Text>
        </View>
        {visible() && (
          <Banner
            status="info"
            title="Scheduled maintenance"
            description="The workspace will be read-only on Sunday from 02:00 to 04:00."
            isDismissable
            collapsible={{ isOpen: detailsOpen(), onOpenChange: (open) => detailsOpen.set(open) }}
            endContent={
              <Button
                label="Review schedule"
                size="sm"
                onClick={() => reviewing.set(true)}
              />
            }
            onDismiss={() => {
              visible.set(false);
              noticeToggle?.focus();
            }}
          >
            <Text>Running tasks will pause and resume after maintenance.</Text>
          </Banner>
        )}
        {reviewing() && <Text>Schedule reviewed</Text>}
        <Banner status="warning" title={<Text>Storage is almost full</Text>} container="section" />
        <Banner status="error" title="Workspace connection failed" collapsible={false}>
          <Text>Check your network connection, then reconnect.</Text>
        </Banner>
        <Banner status="success" title="Preferences saved" />
      </View>
    </Scroll>
  );
}

mount(App);
