import { mount, View } from "nsh";
import { Button, EmptyState, Icon, ToastViewport, useToast } from "astryx-nsh";

function EmptyStateDemo() {
  const showToast = useToast();
  return (
    <View class="p-6">
      <EmptyState
        icon={<Icon icon="search" size="lg" />}
        title="No results found"
        description="Try adjusting your search or filters to find what you need."
        actions={
          <Button
            label="Clear filters"
            variant="secondary"
            onClick={() =>
              showToast({ body: "Demo: your filters would be cleared here" })
            }
          />
        }
      />
    </View>
  );
}

function App() {
  return (
    <ToastViewport>
      <EmptyStateDemo />
    </ToastViewport>
  );
}

mount(App);
