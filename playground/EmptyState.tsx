import { mount, signal, Text, View } from "nsh";
import { Button, EmptyState } from "astryx-nsh";

function App() {
  const filtered = signal(true);
  return (
    <View class="flex-1 justify-center">
      <EmptyState
        title={filtered() ? "No matching projects" : "还没有项目"}
        description={filtered()
          ? "Clear the filters to see all projects."
          : "创建项目后，它会显示在这里。"}
        headingLevel={2}
        isCompact={!filtered()}
        icon={
          <Text class="text-2xl" role="image" accessibilityLabel="Search illustration">
            ⌕
          </Text>
        }
        actions={
          <>
            <Button
              label={filtered() ? "Clear filters" : "清除筛选"}
              variant="primary"
              onClick={() => filtered.set(false)}
            />
            <Button
              label={filtered() ? "Restore filters" : "恢复筛选"}
              onClick={() => filtered.set(true)}
            />
          </>
        }
      />
    </View>
  );
}

mount(App);
