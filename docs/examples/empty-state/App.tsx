import { mount, signal, View } from "nsh";
import { Button, EmptyState, Icon, Text } from "astryx-nsh";

function App() {
  const cleared = signal(false);
  return (
    <View class="gap-3 p-6">
      <EmptyState
        icon={<Icon icon="search" size="lg" />}
        title="No results found"
        description="Try adjusting your search or filter criteria."
        actions={
          <Button
            label="Clear filters"
            variant="secondary"
            onClick={() => cleared.set(true)}
          />
        }
      />
      {cleared() && (
        <Text type="supporting" color="secondary" justify="center">
          Filters cleared
        </Text>
      )}
    </View>
  );
}

mount(App);
