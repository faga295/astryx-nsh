import { computed, untracked, type JSX } from "nsh";
import {
  ContextMenu as NativeContextMenu,
  type ContextMenuProps,
  type ContextMenuTriggerAs,
} from "astryx-nsh/native";
import { resetMediaScope } from "./media-scope";

export type { ContextMenuProps, ContextMenuTriggerAs };

/** Context menu positioned at the cursor or long-press point inside its trigger. */
export function ContextMenu(props: ContextMenuProps): JSX.Element {
  const menuContent = computed((): JSX.Element => {
    const value = props.menuContent;
    return value == null ? value : untracked(() => resetMediaScope(value));
  });

  if ("menuContent" in props) {
    return (
      <NativeContextMenu {...props} menuContent={menuContent()}>
        {props.children}
      </NativeContextMenu>
    );
  }
  return <NativeContextMenu {...props}>{props.children}</NativeContextMenu>;
}
