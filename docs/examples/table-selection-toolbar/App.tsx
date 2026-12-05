import {mount, signal, View} from "nsh";
import {Button, TableSelectionToolbar} from "astryx-nsh";
function App() {
  const count = signal(0);
  return <View><Button label="Select three rows" onClick={() => count.set(3)} />
    <TableSelectionToolbar selection={{selectedCount:count(), hasSelection:count()>0, clearSelection:()=>count.set(0)}} />
  </View>;
}
mount(App);
