import { mount, signal, Text, View } from "nsh";
import { Banner, Button, Icon, TextInput } from "astryx-nsh";
import { defineTheme, Theme } from "astryx-nsh/Theme";

function App() {
  const brandedOn = signal(true);
  const branded = defineTheme({
    name: "branded",
    icons: {
      search: ({ size }) => <Text>{"CUSTOM-SEARCH-" + size}</Text>,
      info: <Text>CUSTOM-INFO</Text>,
    },
  });
  const plain = defineTheme({ name: "plain" });

  return (
    <View>
      <Button label="Toggle theme" onClick={() => brandedOn.set(!brandedOn())} />
      <Theme theme={brandedOn() ? branded : plain}>
        <Icon icon="search" />
        <Button label="Find" size="sm" icon={<Icon icon="search" size="sm" />} />
        <TextInput label="Query" startIcon="search" />
        <Banner status="info" title="Notice" />
        <Theme theme={plain}>
          <Icon icon="search" label="Plain search" />
        </Theme>
      </Theme>
    </View>
  );
}

mount(App);
