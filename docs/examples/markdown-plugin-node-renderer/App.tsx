import { mount, View } from "nsh";
import {
  MarkdownPluginNodeRenderer,
  Text,
  type MarkdownPluginEntry,
} from "astryx-nsh";

const BRAND = Symbol.for("@astryxdesign/core/MarkdownPluginEntry");

const plugin: MarkdownPluginEntry = {
  name: "probe",
  apiVersion: 1,
  [BRAND]: {
    kind: "@astryxdesign/core/MarkdownPluginEntry",
    apiVersion: 1,
    definition: {
      name: "probe",
      apiVersion: 1,
      renderers: {
        badge: {
          render: ({ node }: { node: { source?: string; data?: { label?: string } } }) => (
            <Text type="label">{`Custom node: ${node.source ?? node.data?.label ?? ""}`}</Text>
          ),
          toText: () => "custom node",
        },
      },
    },
  },
} as MarkdownPluginEntry;

const node = {
  type: "extension",
  plugin: "probe",
  name: "badge",
  display: "block",
  source: "Deployment ready",
  data: { label: "Deployment ready" },
};

const fallbackNode = {
  type: "extension",
  plugin: "missing",
  name: "badge",
  display: "block",
  source: "Fallback source text",
  data: {},
};

function App() {
  return (
    <View class="p-6 flex-col gap-3">
      <MarkdownPluginNodeRenderer plugins={[plugin]} node={node as never} />
      <MarkdownPluginNodeRenderer plugins={[plugin]} node={fallbackNode as never} />
    </View>
  );
}

mount(App);
