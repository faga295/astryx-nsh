import * as rootExports from "astryx-nsh";
import {
  CommandPalette, CommandPaletteEmpty, CommandPaletteFooter, CommandPaletteGroup, CommandPaletteList,
  createStaticSource, createSwipe, DropdownMenu, HStack, Tokenizer, Typeahead, VStack,
  type ButtonClickEvent, type CheckboxChangeEvent, type DropdownMenuDividerData, type DropdownMenuItemData,
  type DropdownMenuOption, type DropdownMenuSection, type Swipe,
} from "astryx-nsh";
import { useLinkComponent, useLinkify } from "astryx-nsh/Link";
import { defineTheme, Theme } from "astryx-nsh/Theme";

export function checkComponentTypes(
  clickEvent?: ButtonClickEvent,
  changeEvent?: CheckboxChangeEvent,
) {
  void [clickEvent, changeEvent, useLinkComponent, useLinkify, defineTheme, Theme];

  // @ts-expect-error Internal runtime bridges are not part of the Package Surface.
  void rootExports.NativeContentBridge;
  // @ts-expect-error Internal router projection element is not part of the Package Surface.
  void rootExports.NativeRouterLink;
  // @ts-expect-error Opaque event interfaces are not runtime class values.
  void rootExports.ButtonClickEvent;

  const source = createStaticSource([{ id: "one", label: "One" }]);
  // @ts-expect-error Internal source lifetime flags are hidden behind TSX search wrappers.
  const leakedTypeahead = <Typeahead searchSource={source} __externalSourceLifetime />;
  // @ts-expect-error Internal source lifetime flags are hidden on Tokenizer too.
  const leakedTokenizer = <Tokenizer value={[]} searchSource={source} __externalSourceLifetime />;
  // @ts-expect-error Internal source lifetime flags are hidden on CommandPalette too.
  const leakedPalette = <CommandPalette isOpen onClose={() => {}} searchSource={source} __externalSourceLifetime />;
  void [leakedTypeahead, leakedTokenizer, leakedPalette];

  const paletteParts = [CommandPaletteList, CommandPaletteGroup, CommandPaletteEmpty, CommandPaletteFooter];
  void paletteParts;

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
