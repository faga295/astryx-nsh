import {
  createSwipe, DropdownMenu, HStack, VStack,
  type DropdownMenuDividerData, type DropdownMenuItemData,
  type DropdownMenuOption, type DropdownMenuSection, type Swipe,
} from "astryx-nsh";

export function checkComponentTypes() {
  const item: DropdownMenuItemData = { id: "copy", label: "Copy" };
  const divider: DropdownMenuDividerData = { type: "divider" };
  const section: DropdownMenuSection = { type: "section", items: [item] };
  const options: DropdownMenuOption[] = [{ label: "More", items: [item, divider, section] }];
  // @ts-expect-error A section needs rows.
  options.push({ type: "section", title: "Edit" });
  // @ts-expect-error An action needs a label.
  options.push({ id: "missing-label" });

  const swipe = createSwipe({
    leading: [{ id: "archive", label: "Archive", onActivate: ({ id }) => {
      const action: "archive" | "delete" = id;
      return action;
    } }],
    trailing: [{ id: "delete", label: "Delete", onActivate: () => {} }] as const,
  });
  const exact: Swipe<"archive" | "delete"> = swipe;
  // @ts-expect-error The delete action also belongs to this swipe.
  const incomplete: Swipe<"archive"> = swipe;
  void [exact, incomplete];

  // @ts-expect-error HStack only distributes free space on the horizontal axis.
  const wrongAxis = <HStack vAlign="between" />;
  // @ts-expect-error VStack fixes its direction.
  const wrongDirection = <VStack direction="horizontal" />;
  void [wrongAxis, wrongDirection];
  return <VStack hAlign="stretch" vAlign="between">
    <HStack hAlign="between" vAlign="stretch"><DropdownMenu items={options} /></HStack>
  </VStack>;
}
