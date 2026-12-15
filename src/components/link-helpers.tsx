import "./web-attributes";
import type { JSX } from "nsh";
import { Link, NativeRouterLink, type LinkComponentType, type LinkProps } from "astryx-nsh/native";
export { Link, LinkProvider } from "astryx-nsh/native";
export type { LinkComponentType, LinkProps, LinkProviderProps } from "astryx-nsh/native";

/** Resolve the renderer at the link's native owner, including a surrounding LinkProvider. */
export function useLinkComponent(as?: LinkComponentType) {
  return (props: LinkProps) => <NativeRouterLink {...props} as={as} />;
}

export interface LinkifyPattern {
  pattern: RegExp;
  href: (match: RegExpMatchArray) => string;
  label?: (match: RegExpMatchArray) => string;
  isExternal?: boolean;
}

export interface UseLinkifyOptions {
  patterns?: LinkifyPattern[];
  hasBuiltins?: boolean;
}

const builtins: LinkifyPattern[] = [
  { pattern: /https?:\/\/[^\s<>'")\]},]+/g, href: m => m[0], isExternal: true },
  { pattern: /(?<![a-zA-Z0-9._%+-])[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/g, href: m => "mailto:" + m[0] },
];

/** Custom patterns win ties. Overlapping matches keep the first accepted range. */
export function useLinkify(text: string, options: UseLinkifyOptions = {}): JSX.Element[] {
  const patterns = [...(options.patterns ?? []), ...(options.hasBuiltins === false ? [] : builtins)];
  const matches = patterns.flatMap(p => {
    const flags = p.pattern.global ? p.pattern.flags : p.pattern.flags + "g";
    return Array.from(text.matchAll(new RegExp(p.pattern.source, flags)), match => ({
      start: match.index!, end: match.index! + match[0].length,
      href: p.href(match), label: p.label?.(match) ?? match[0], external: p.isExternal ?? false,
    }));
  }).sort((a, b) => a.start - b.start);
  const result: JSX.Element[] = [];
  let cursor = 0;
  for (const match of matches) {
    if (match.start < cursor || match.start === match.end) continue;
    if (cursor < match.start) result.push(text.slice(cursor, match.start));
    result.push(<Link href={match.href} isExternalLink={match.external}>{match.label}</Link>);
    cursor = match.end;
  }
  if (!result.length || cursor < text.length) result.push(text.slice(cursor));
  return result;
}
