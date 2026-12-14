import { context, type JSX } from "nsh";
import {
  CheckIndicator,
  CheckboxIndicator,
  NativeIndicatorProvider,
  RadioIndicator,
  type IndicatorSize,
} from "astryx-nsh/native";

export { CheckIndicator, CheckboxIndicator, RadioIndicator };
export type { IndicatorSize };

export type IndicatorPosition = "start" | "end";

export interface IndicatorFamilyMap {
  singleSelection: "unchecked" | "checked";
  multiSelection: "unchecked" | "checked" | "indeterminate";
  activity: "busy";
  disclosure: "collapsed" | "expanded";
}

export type IndicatorFamily = keyof IndicatorFamilyMap & string;

export type IndicatorState<F extends IndicatorFamily = IndicatorFamily> =
  IndicatorFamilyMap[F];

export interface IndicatorProps<F extends IndicatorFamily = IndicatorFamily> {
  state: IndicatorState<F>;
  size?: IndicatorSize;
  isDisabled?: boolean;
  children?: JSX.Element;
  testID?: string;
}

export type IndicatorComponent<F extends IndicatorFamily = IndicatorFamily> = (
  props: IndicatorProps<F>,
) => JSX.Element;

export interface IndicatorMap {
  check: "singleSelection";
  radio: "singleSelection";
  checkbox: "multiSelection";
  spinner: "activity";
  "tree-disclosure": "disclosure";
}

export type IndicatorName = keyof IndicatorMap & string;

export type IndicatorNameOfFamily<F extends IndicatorFamily> = {
  [N in IndicatorName]: IndicatorMap[N] extends F ? N : never;
}[IndicatorName];

export type IndicatorRegistry = {
  [N in IndicatorName]?: IndicatorComponent<IndicatorMap[N]>;
};

export type CoreIndicatorName = "check" | "checkbox" | "radio";

export const defaultIndicators: {
  [N in CoreIndicatorName]: IndicatorComponent<IndicatorMap[N]>;
} = {
  check: CheckIndicator as IndicatorComponent<"singleSelection">,
  checkbox: CheckboxIndicator as IndicatorComponent<"multiSelection">,
  radio: RadioIndicator as IndicatorComponent<"singleSelection">,
};

export type IndicatorRegistrySource =
  | IndicatorRegistry
  | { readonly indicators?: IndicatorRegistry }
  | string
  | null
  | undefined;

const indicatorContext = context<(() => IndicatorRegistry | null) | null>(null);

export interface IndicatorProviderProps {
  /** Custom indicator overrides merged onto the default indicator registry for this subtree. */
  indicators?: IndicatorRegistrySource;
  children?: JSX.Element;
}

/** Provide custom indicator overrides consumed by `useIndicator` and native host controls. */
export function IndicatorProvider(props: IndicatorProviderProps): JSX.Element {
  const parent = indicatorContext();
  const getMerged = (): IndicatorRegistry | null => {
    const p = parent ? parent() : null;
    const r = resolveRegistry(props.indicators);
    return p || r ? { ...(p ?? {}), ...(r ?? {}) } : null;
  };
  return (
    <indicatorContext.Provider value={getMerged}>
      {() => (
        <NativeIndicatorProvider
          hasCheckbox={Boolean(resolveRegistry(props.indicators)?.checkbox)}
          renderCheckbox={(req) => () => {
            const Comp = resolveRegistry(props.indicators)?.checkbox;
            return Comp
              ? Comp({
                  state: req.state,
                  size: req.size,
                  isDisabled: req.isDisabled,
                })
              : null;
          }}
          hasRadio={Boolean(resolveRegistry(props.indicators)?.radio)}
          renderRadio={(req) => () => {
            const Comp = resolveRegistry(props.indicators)?.radio;
            return Comp
              ? Comp({
                  state: req.state,
                  size: req.size,
                  isDisabled: req.isDisabled,
                })
              : null;
          }}
        >
          {props.children}
        </NativeIndicatorProvider>
      )}
    </indicatorContext.Provider>
  );
}

function resolveRegistry(
  source: IndicatorRegistrySource,
): IndicatorRegistry | null {
  if (!source || typeof source === "string") return null;
  if ("indicators" in source && source.indicators) {
    return source.indicators;
  }
  return source as IndicatorRegistry;
}

export function getIndicator<N extends CoreIndicatorName>(
  name: N,
  source?: IndicatorRegistrySource,
): IndicatorComponent<IndicatorMap[N]>;
export function getIndicator<N extends IndicatorName>(
  name: N,
  source?: IndicatorRegistrySource,
): IndicatorComponent<IndicatorMap[N]> | undefined;
export function getIndicator(
  name: IndicatorName,
  source?: IndicatorRegistrySource,
): IndicatorComponent | undefined {
  const override = resolveRegistry(source)?.[name];
  return (override ??
    (defaultIndicators as Partial<Record<IndicatorName, IndicatorComponent>>)[
      name
    ]) as IndicatorComponent | undefined;
}

export function useIndicator<N extends CoreIndicatorName>(
  name: N,
): IndicatorComponent<IndicatorMap[N]>;
export function useIndicator<N extends IndicatorName>(
  name: N,
): IndicatorComponent<IndicatorMap[N]> | undefined;
export function useIndicator(
  name: IndicatorName,
): IndicatorComponent | undefined {
  const getRegistry = indicatorContext();
  if (!getRegistry) {
    return getIndicator(name);
  }
  const initial = getIndicator(name, getRegistry());
  if (!initial) {
    return undefined;
  }
  return ((indicatorProps: IndicatorProps<any>) =>
    (() => {
      const Comp = getIndicator(name, getRegistry());
      return Comp ? Comp(indicatorProps) : null;
    }) as unknown as JSX.Element) as IndicatorComponent;
}
