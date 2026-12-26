import { computed, View, type JSX } from "nsh";
import {
  CodeDiff as NativeCodeDiff,
  splitUnifiedDiff,
  type CodeDiffChangeIndicator,
  type CodeDiffInlineHighlight,
  type CodeDiffLineRef,
  type CodeDiffProps as NativeCodeDiffProps,
  type CodeDiffSource,
  type CodeDiffViewMode,
  type UnifiedDiffFile,
} from "astryx-nsh/native";

export { splitUnifiedDiff };
export type {
  CodeDiffChangeIndicator,
  CodeDiffInlineHighlight,
  CodeDiffLineRef,
  CodeDiffSource,
  CodeDiffViewMode,
  UnifiedDiffFile,
};

export type CodeDiffProps = Omit<
  NativeCodeDiffProps,
  "renderLineAnnotation" | "syntaxTheme"
> & {
  renderLineAnnotation?:
    | ((ref: CodeDiffLineRef) => JSX.Element | null | false | undefined)
    | null;
  syntaxTheme?: NativeCodeDiffProps["syntaxTheme"];
};

/**
 * Read-only, syntax-highlighted diff of one file for code review surfaces.
 */
export function CodeDiff(props: CodeDiffProps): JSX.Element {
  const wrappedAnnotation = computed(() => {
    const userRender = props.renderLineAnnotation;
    if (!userRender) return undefined;
    return (lineRef: CodeDiffLineRef): JSX.Element | null => {
      const rendered = userRender(lineRef);
      if (rendered == null || typeof rendered === "boolean" || rendered === "") {
        return null;
      }
      return (
        <View
          style={{
            width: "100%",
            paddingLeft: 12,
            paddingRight: 12,
            paddingTop: 8,
            paddingBottom: 8,
          }}
        >
          {rendered}
        </View>
      );
    };
  });

  return (
    <NativeCodeDiff
      {...props}
      renderLineAnnotation={wrappedAnnotation()}
    />
  );
}
