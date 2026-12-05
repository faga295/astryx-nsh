import { context, type JSX } from "nsh";
import {
  NavHeadingMenu as NativeNavHeadingMenu,
  NavHeadingMenuItem as NativeNavHeadingMenuItem,
  type NavHeadingMenuItemProps as NativeNavHeadingMenuItemProps,
  type NavHeadingMenuProps as NativeNavHeadingMenuProps,
  type NavHeadingMenuSize,
} from "astryx-nsh/native";

export type { NavHeadingMenuSize };

export interface NavHeadingCloseContextValue {
  closeMenu: () => void;
}

export interface NavHeadingMenuContextValue {
  size: NavHeadingMenuSize;
  closeMenu: () => void;
}

export type NavHeadingMenuProps = NativeNavHeadingMenuProps;
export type NavHeadingMenuItemProps = NativeNavHeadingMenuItemProps;

export const NavHeadingCloseContext =
  context<NavHeadingCloseContextValue | null>(null);

export function useNavHeadingCloseContext(): NavHeadingCloseContextValue | null {
  return NavHeadingCloseContext();
}

export const NavHeadingMenuContext =
  context<NavHeadingMenuContextValue | null>(null);

export function useNavHeadingMenuContext(): NavHeadingMenuContextValue | null {
  return NavHeadingMenuContext();
}

export function NavHeadingMenu(props: NavHeadingMenuProps): JSX.Element {
  const closeCtx = useNavHeadingCloseContext();
  const closeMenu = () => {
    closeCtx?.closeMenu();
    props.onClose?.();
  };
  const size: NavHeadingMenuSize = props.size ?? "md";

  return (
    <NavHeadingMenuContext.Provider value={{ size, closeMenu }}>
      <NativeNavHeadingMenu {...props} size={size} onClose={closeMenu} />
    </NavHeadingMenuContext.Provider>
  );
}

export function NavHeadingMenuItem(
  props: NavHeadingMenuItemProps,
): JSX.Element {
  return <NativeNavHeadingMenuItem {...props} />;
}
