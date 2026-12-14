import { mount, signal, View } from "nsh";
import { BreadcrumbItem, Breadcrumbs, Icon, Text, VStack } from "astryx-nsh";

const projects = ["Atlas", "Beacon", "Cobalt"] as const;

function App() {
  const project = signal<(typeof projects)[number]>("Atlas");
  const location = signal("Atlas / Settings");

  return (
    <View class="p-6">
      <VStack gap={3}>
        <Breadcrumbs label="Project trail">
          <BreadcrumbItem
            href="/"
            startIcon={<Icon icon="home" size="sm" />}
            onClick={(event) => {
              event.preventDefault();
              location.set("Workspace");
            }}
          >
            Workspace
          </BreadcrumbItem>
          <BreadcrumbItem
            menu={projects.map((name) => ({
              label: name,
              onClick: () => {
                project.set(name);
                location.set(`${name} / Settings`);
              },
            }))}
          >
            {project()}
          </BreadcrumbItem>
          <BreadcrumbItem isCurrent>Settings</BreadcrumbItem>
        </Breadcrumbs>
        <Text type="supporting">{`Location: ${location()}`}</Text>
      </VStack>
    </View>
  );
}

mount(App);
