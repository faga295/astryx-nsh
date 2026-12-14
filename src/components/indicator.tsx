import { context, type JSX } from "nsh";
import {
  CheckIndicator,
  CheckboxIndicator,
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

const indicatorContext = context<IndicatorRegistry | null>(null);

export interface IndicatorProviderProps {
  /** Custom indicator overrides merged onto the default indicator registry for this subtree. */
  indicators?: IndicatorRegistrySource;
  children?: JSX.Element;
}

/** Provide custom indicator overrides consumed by `useIndicator` within this subtree. */
export function IndicatorProvider(props: IndicatorProviderProps): JSX.Element {
  const parent = indicatorContext();
  const resolved = resolveRegistry(props.indicators);
  const merged =
    parent || resolved ? { ...(parent ?? {}), ...(resolved ?? {}) } : null;
  return (
    <indicatorContext.Provider value={merged}>
      {props.children}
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
  return getIndicator(name, indicatorContext());
}
