import { mount, signal, Text, View } from "nsh";
import { Button, MobileNav, type MobileNavSide } from "astryx-nsh";

const pages = ["Overview", "Deployments", "Settings"] as const;

function App() {
  const open = signal(false);
  const side = signal<MobileNavSide>("start");
  const section = signal<string>("Overview");

  function selectPage(name: string) {
    section.set(name);
    open.set(false);
  }

  return (
    <View class="gap-4 p-6">
      <View class="flex-row gap-2">
        <Button
          label="Open navigation"
          variant="primary"
          onClick={() => open.set(true)}
        />
        <Button
          label={side() === "start" ? "Side: Start" : "Side: End"}
          onClick={() => side.set(side() === "start" ? "end" : "start")}
        />
      </View>
      <Text>{"Section: " + section()}</Text>
      <MobileNav
        isOpen={open()}
        onOpenChange={(next) => open.set(next)}
        header="Workspace"
        side={side()}
        width={300}
      >
        <View class="gap-2">
          {pages.map((name) => (
            <Button
              label={name}
              variant={section() === name ? "primary" : "ghost"}
              onClick={() => selectPage(name)}
            />
          ))}
        </View>
      </MobileNav>
    </View>
  );
}

mount(App);
