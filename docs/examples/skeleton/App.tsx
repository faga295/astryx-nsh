import { mount, View } from "nsh";
import { Skeleton } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <Skeleton width={320} height={80} />
    </View>
  );
}

mount(App);
