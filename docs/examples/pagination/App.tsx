import { mount, signal, View } from "nsh";
import { Pagination, Stack } from "astryx-nsh";

function App() {
  const pagesPage = signal(3);
  const countPage = signal(2);
  const compactPage = signal(5);
  const dotsPage = signal(3);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={5} hAlign="center" width="100%">
        <Pagination
          label="Dots pagination"
          page={dotsPage()}
          onChange={(next) => dotsPage.set(next)}
          totalPages={8}
          variant="dots"
        />
        <Pagination
          label="Compact pagination"
          page={compactPage()}
          onChange={(next) => compactPage.set(next)}
          totalPages={10}
          variant="compact"
        />
        <Pagination
          label="Count pagination"
          page={countPage()}
          onChange={(next) => countPage.set(next)}
          totalItems={200}
          pageSize={20}
          variant="count"
        />
        <Pagination
          label="Pages pagination"
          page={pagesPage()}
          onChange={(next) => pagesPage.set(next)}
          totalItems={200}
          pageSize={10}
          variant="pages"
        />
      </Stack>
    </View>
  );
}

mount(App);
