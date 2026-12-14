import type { JSX } from "nsh";
import {
  Avatar as NativeAvatar,
  AvatarLinkContent,
  type AvatarProps as NativeAvatarProps,
} from "astryx-nsh/native";

export type AvatarProps = Omit<NativeAvatarProps, "__linkContent">;

/** A profile image, falling back to a second image, initials, then a silhouette. */
export function Avatar(props: AvatarProps): JSX.Element {
  return <NativeAvatar {...props} __linkContent={<AvatarLinkContent />} />;
}
