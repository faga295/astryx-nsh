import { mount, signal, View } from "nsh";
import { Icon, InputGroup, InputGroupText, Stack, TextInput } from "astryx-nsh";

function App() {
  const budget = signal("250");
  const query = signal("");
  const domain = signal("astryx");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4} width="100%" maxWidth={400}>
        <InputGroup label="Monthly budget">
          <InputGroupText>$</InputGroupText>
          <TextInput
            label="Amount in USD"
            isLabelHidden
            value={budget()}
            onChange={(next) => budget.set(next)}
            placeholder="0.00"
          />
          <InputGroupText>USD</InputGroupText>
        </InputGroup>
        <InputGroup label="Quick filter" size="sm">
          <InputGroupText>
            <Icon icon="search" size="sm" />
          </InputGroupText>
          <TextInput
            label="Filter packages"
            isLabelHidden
            value={query()}
            onChange={(next) => query.set(next)}
            placeholder="Filter packages..."
          />
        </InputGroup>
        <InputGroup label="Project subdomain" size="lg">
          <InputGroupText>https://</InputGroupText>
          <TextInput
            label="Subdomain"
            isLabelHidden
            value={domain()}
            onChange={(next) => domain.set(next)}
            placeholder="project"
          />
          <InputGroupText>.dev</InputGroupText>
        </InputGroup>
      </Stack>
    </View>
  );
}

mount(App);
