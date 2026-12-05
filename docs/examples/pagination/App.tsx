import { mount, signal, View } from "nsh";
import { Pagination } from "astryx-nsh";

function App() {
  const page = signal(1);
  const pageSize = signal(10);
  return <View class="p-6">
    <Pagination
      page={page()}
      totalItems={95}
      pageSize={pageSize()}
      pageSizeOptions={[10, 25, 50]}
      onChange={next => page.set(next)}
      onPageSizeChange={size => pageSize.set(size)}
    />
  </View>;
}

mount(App);
