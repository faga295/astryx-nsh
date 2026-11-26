import { mount, setTheme, View, Text } from "nsh";
import { Button as BaseButton } from "nsh/base";
import { Button } from "astryx-nsh";

function App() {
  const brand = {
    cssVars: {
      light: { "astryx-accent": "#355538" },
      dark: { "astryx-accent": "#bbd9a9" },
    },
  };
  return (
    <View class="flex-1 gap-4 p-6">
      <Button label="Accent" variant="primary" />
      <BaseButton onPress={() => setTheme(brand)}>
        <Text>Apply brand</Text>
      </BaseButton>
      <BaseButton onPress={() => setTheme(null)}>
        <Text>Restore Neutral</Text>
      </BaseButton>
    </View>
  );
}

mount(App);
