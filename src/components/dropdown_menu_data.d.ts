export interface DropdownMenuItemData extends Pick<DropdownMenuItemProps,
  "icon" | "onClick" | "isDisabled" | "variant" | "description" | "endContent" | "hasCloseOnSelect" | "href"
> {
  type?: never;
  id?: string;
  label: JSX.Element;
  items?: DropdownMenuOption[];
}

export interface DropdownMenuDividerData {
  type: "divider";
  id?: string;
}

export interface DropdownMenuSection {
  type: "section";
  id?: string;
  title?: string;
  items: DropdownMenuItemData[];
}

export type DropdownMenuOption = DropdownMenuItemData | DropdownMenuDividerData | DropdownMenuSection;
