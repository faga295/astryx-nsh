import {mount, signal, View} from "nsh";
import {Button, Toast} from "astryx-nsh";
function App() {
  const shown = signal(false);
  return <View><Button label="Notify" onClick={()=>shown.set(true)} />
    {shown() && <Toast type="info" body="Changes saved" isAutoHide autoHideDuration={5000} gestureDirection={1} onDismiss={()=>shown.set(false)} />}
  </View>;
}
mount(App);
