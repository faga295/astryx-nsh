import { mount, signal, View } from "nsh";
import { Button, TableSelectionToolbar } from "astryx-nsh";

function App() {
  const count = signal(3);
  return (
    <View class="gap-3 p-6">
      <TableSelectionToolbar
        selection={{
          selectedCount: count(),
          hasSelection: count() > 0,
          clearSelection: () => count.set(0),
        }}
        startContent={
          <Button
            label="Archive"
            variant="ghost"
            onClick={() => count.set(0)}
          />
        }
      />
      {() =>
        count() === 0 ? (
          <Button label="Select 3 rows" onClick={() => count.set(3)} />
        ) : null
      }
    </View>
  );
}

mount(App);
