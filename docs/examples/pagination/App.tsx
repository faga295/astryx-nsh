import { mount, signal, View } from "nsh";
import { Pagination } from "astryx-nsh";

function App() {
  const page = signal(1);
  return (
    <View class="p-6">
      <Pagination
        page={page()}
        totalItems={100}
        pageSize={10}
        variant="pages"
        onChange={(next) => page.set(next)}
      />
    </View>
  );
}

mount(App);
