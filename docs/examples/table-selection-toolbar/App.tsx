import { mount, signal, View } from "nsh";
import { Button, Section, TableSelectionToolbar } from "astryx-nsh";

function App() {
  const count = signal(3);
  return (
    <View class="gap-3 p-6">
      <Section padding={4}>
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
      </Section>
      {() =>
        count() === 0 ? (
          <Button label="Select 3 rows" onClick={() => count.set(3)} />
        ) : null
      }
    </View>
  );
}

mount(App);
