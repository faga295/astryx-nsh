import { readFileSync } from "node:fs";
import { publicDir } from "astro:config/server";

const relatedProps = new Map([
  ["ChatComposer", ["ChatComposerInput", "ChatComposerDrawer", "ChatSendButton", "ChatComposerTokenElement", "ChatTokenizedText"]],
  ["ChatLayout", ["ChatLayoutScrollButton", "ChatMessageList"]],
  ["ChatMessage", ["ChatMessageBubble", "ChatMessageMetadata"]],
  ["DropdownMenu", ["DropdownMenuItem", "DropdownMenuSubMenu"]],
  ["Field", ["FieldLabel"]],
  ["Selector", ["SelectorOption"]],
  ["Link", ["LinkProvider"]],
  ["List", ["ListItem"]],
  ["AppShell", ["AppShellMobileContext"]],
  ["TabList", ["Tab", "TabMenu", "TabPanel", "TabListContext"]],
  ["Stack", ["HStack", "VStack", "StackItem"]],
]);

const relatedTypes = new Map([
  ["AppShell", ["MobileNavConfig", "AppShellMobileContextValue"]],
  ["TabList", ["TabMenuOption", "TabListState"]],
  ["TreeList", ["TreeListItemData"]],
]);

export function readSample(name: string) {
  return readFileSync(new URL(`samples/${name}`, publicDir), "utf8");
}

export function readComponentApi(component: string) {
  const api = readSample("api.d.ts");
  const names = [
    ...[component, ...(relatedProps.get(component) ?? [])].map((name) => name + "Props"),
    ...(relatedTypes.get(component) ?? []),
  ];
  const props = names.flatMap((name) => {
    const declaration = api.match(
      new RegExp("export interface " + name + "\\b[^{}]*\\{[\\s\\S]*?\\n\\}"),
    );
    return declaration ? [declaration[0]] : [];
  });
  return (props.length ? props.join("\n\n") : api).trim();
}
