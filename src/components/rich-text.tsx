import type { JSX } from "nsh";
import {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  RichTextEditorLinkPopoverPlugin,
  RichTextEditorSelectionToolbar,
  RichTextEditorTablePlugin,
  RichTextEditorToolbar,
  RichTextView,
  displayUrl,
  editorStateJsonToMarkdown,
  isOpenableUrl,
  markdownToEditorStateJson,
  sanitizeUrl,
  toLinkHref,
  validateUrl,
  type RichTextEditorAutoLinkPluginProps,
  type RichTextEditorHandle,
  type RichTextEditorLinkPopoverPluginProps,
  type RichTextEditorPlugins,
  type RichTextEditorProps,
  type RichTextEditorSelectionToolbarProps,
  type RichTextEditorTablePluginProps,
  type RichTextEditorToolbarProps,
  type RichTextViewPlugins,
  type RichTextViewProps,
} from "astryx-nsh/native";

export {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  RichTextEditorLinkPopoverPlugin,
  RichTextEditorSelectionToolbar,
  RichTextEditorTablePlugin,
  RichTextEditorToolbar,
  RichTextView,
  displayUrl,
  editorStateJsonToMarkdown,
  editorStateJsonToMarkdown as editorStateJSONToMarkdown,
  isOpenableUrl,
  markdownToEditorStateJson,
  markdownToEditorStateJson as markdownToEditorStateJSON,
  sanitizeUrl,
  toLinkHref,
  validateUrl,
};

export type {
  RichTextEditorAutoLinkPluginProps,
  RichTextEditorHandle,
  RichTextEditorLinkPopoverPluginProps,
  RichTextEditorPlugins,
  RichTextEditorProps,
  RichTextEditorSelectionToolbarProps,
  RichTextEditorTablePluginProps,
  RichTextEditorToolbarProps,
  RichTextViewPlugins,
  RichTextViewProps,
};

/** Stable icon registry keys used by `RichTextEditorToolbar` and `RichTextEditorSelectionToolbar`. */
export const RICHTEXT_ICON_KEYS = Object.freeze({
  bold: "richtext:bold",
  italic: "richtext:italic",
  underline: "richtext:underline",
  strikethrough: "richtext:strikethrough",
  code: "richtext:code",
  link: "richtext:link",
  paragraph: "richtext:paragraph",
  h1: "richtext:h1",
  h2: "richtext:h2",
  h3: "richtext:h3",
  quote: "richtext:quote",
  bullet: "richtext:bullet",
  number: "richtext:number",
  undo: "richtext:undo",
  redo: "richtext:redo",
} as const);

export type ToolbarIconName = keyof typeof RICHTEXT_ICON_KEYS;

/** Attributes written onto links created to open in a new tab. */
export const NEW_TAB_LINK_ATTRIBUTES = Object.freeze({
  target: "_blank",
  rel: "noopener noreferrer",
} as const);

export interface LinkMatcherMatch {
  index: number;
  length: number;
  text: string;
  url: string;
  attributes?: {
    target?: string;
    rel?: string;
  };
}

export type LinkMatcher = (text: string) => LinkMatcherMatch | null;

const URL_MATCHER =
  /((https?:\/\/(www\.)?)|(www\.))[-a-zA-Z0-9@:%._+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b([-a-zA-Z0-9()@:%_+.~#?&//=]*)/;

const EMAIL_MATCHER =
  /(([^<>()[\]\\.,;:\s@"]+(\.[^<>()[\]\\.,;:\s@"]+)*)|(".+"))@((\[[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}])|(([a-zA-Z\-0-9]+\.)+[a-zA-Z]{2,}))/;

/** Default URL and email auto-link matchers carrying `NEW_TAB_LINK_ATTRIBUTES`. */
export const DEFAULT_LINK_MATCHERS: LinkMatcher[] = [
  (text: string): LinkMatcherMatch | null => {
    const match = URL_MATCHER.exec(text);
    if (match == null) return null;
    const matched = match[0];
    return {
      index: match.index,
      length: matched.length,
      text: matched,
      url: sanitizeUrl(matched),
      attributes: { ...NEW_TAB_LINK_ATTRIBUTES },
    };
  },
  (text: string): LinkMatcherMatch | null => {
    const match = EMAIL_MATCHER.exec(text);
    if (match == null) return null;
    const matched = match[0];
    return {
      index: match.index,
      length: matched.length,
      text: matched,
      url: `mailto:${matched}`,
      attributes: { ...NEW_TAB_LINK_ATTRIBUTES },
    };
  },
];

/** Minimal shape of a Markdown plugin entry accepted by `createRichTextExtension`. */
export interface RichTextMarkdownPluginEntry {
  readonly name: string;
  readonly transform?: unknown;
  readonly [key: string]: unknown;
}

/** One Markdown plugin adopted by RichText. */
export interface RichTextMarkdownExtension {
  readonly name: string;
  readonly plugin: RichTextMarkdownPluginEntry;
}

/** Error thrown when RichText cannot adopt a Markdown plugin or configuration. */
export class RichTextExtensionError extends Error {
  readonly plugin: string;
  readonly capability: string;
  readonly claimant: string | null;

  constructor(plugin: string, capability: string, claimant: string | null) {
    super(
      claimant == null
        ? `RichText cannot adopt Markdown plugin "${plugin}": RichText does not run its ${capability}.`
        : `RichText cannot use Markdown plugin "${plugin}" with ${claimant}: both claim its ${capability}.`,
    );
    this.name = "RichTextExtensionError";
    this.plugin = plugin;
    this.capability = capability;
    this.claimant = claimant;
  }
}

/**
 * Adopts a Markdown plugin for RichText. Rejects any plugin that declares a
 * `transform` with `RichTextExtensionError`.
 */
export function createRichTextExtension(
  plugin: RichTextMarkdownPluginEntry,
): RichTextMarkdownExtension {
  if (plugin.transform != null) {
    throw new RichTextExtensionError(plugin.name, "transform", null);
  }
  return Object.freeze({ name: plugin.name, plugin });
}

/** Marker object to explicitly disable a built-in slot inside named `plugins`. */
export const RICHTEXT_PLUGIN_OFF: JSX.Element = Object.freeze({
  __astryxRichTextPluginOff: true,
}) as unknown as JSX.Element;
