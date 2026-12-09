import type {
  PowerSearchConfig, PowerSearchField, PowerSearchFilter, PowerSearchOperator, SelectorOptionData,
} from "astryx-nsh/native";

type FieldTypes = {
  string: string;
  number: number;
  boolean: boolean;
  date: Date | number;
  enum: string;
  enum_list: readonly string[];
  string_list: readonly string[];
};

export interface FieldDefinition<K extends string = string, T extends keyof FieldTypes = keyof FieldTypes> {
  readonly key: K;
  readonly type: T;
  readonly label?: string;
  readonly enumValues?: ReadonlyArray<Pick<SelectorOptionData, "value" | "icon"> & { readonly label: string }>;
}

export type InferData<D extends readonly FieldDefinition[]> = {
  [F in D[number] as F["key"]]: FieldTypes[F["type"]];
};

function buildField(field: FieldDefinition): PowerSearchField {
  const operators: PowerSearchOperator[] = [];
  function add(type: string, ...keys: string[]) {
    for (const key of keys) {
      const catalogKey = key.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
      const value = type === "enum" || type === "enum_list"
        ? { type, values: [...(field.enumValues ?? [])] }
        : { type };
      operators.push({ key, i18nKey: "@astryx.powersearch.operator." + catalogKey, value });
    }
  }
  switch (field.type) {
    case "string":
      add("string", "contains", "not_contains", "starts_with", "not_starts_with", "ends_with", "not_ends_with", "is", "is_not");
      break;
    case "number":
      add("float", "equals", "not_equals", "greater_than", "less_than", "greater_than_or_equal", "less_than_or_equal");
      break;
    case "date":
      add("date_absolute", "before", "after");
      add("date_range", "between");
      break;
    case "boolean":
      add("empty", "is_true", "is_false");
      break;
    case "enum":
      add("enum", "is", "is_not");
      add("enum_list", "is_any_of", "is_none_of");
      break;
    case "enum_list":
    case "string_list":
      add(field.type, "is_any_of", "is_none_of");
      break;
  }
  return { key: field.key, label: field.label ?? field.key, operators,
    defaultOperator: field.type === "date" ? "after" : operators[0].key };
}

const secondsByUnit: Readonly<Record<string, number>> = {
  second: 1, minute: 60, hour: 3600, day: 86400, week: 604800, month: 2592000, year: 31536000,
};

function rangeEndpoint(part: unknown, now: number): number {
  if (!part || typeof part !== "object" || !("type" in part)) return NaN;
  switch (part.type) {
    case "NOW": return Math.floor(now);
    case "ABSOLUTE": return "unixSeconds" in part && typeof part.unixSeconds === "number" ? part.unixSeconds : NaN;
    case "RELATIVE":
      if ("backValue" in part && typeof part.backValue === "number" && "unit" in part && typeof part.unit === "string") {
        return Math.floor(now - part.backValue * secondsByUnit[part.unit]);
      }
  }
  return NaN;
}

function matches(row: Record<string, unknown>, filter: PowerSearchFilter): boolean {
  const actual = row[filter.field];
  const op = filter.operator;
  const { type, value, unixSeconds } = filter.value;
  switch (type) {
    case "empty":
      if (op === "is_true") return Boolean(actual);
      if (op === "is_false") return !actual;
      return true;
    case "boolean": {
      if (typeof value !== "boolean") return false;
      const flag = Boolean(actual);
      if (op === "is_true") return flag;
      if (op === "is_false") return !flag;
      if (op === "is_not" || op === "not_equals") return flag !== value;
      return flag === value;
    }
    case "string": {
      if (typeof actual !== "string" || typeof value !== "string") return false;
      const text = actual.toLowerCase();
      const needle = value.toLowerCase();
      switch (op) {
        case "contains": return text.includes(needle);
        case "not_contains": return !text.includes(needle);
        case "starts_with": return text.startsWith(needle);
        case "not_starts_with": return !text.startsWith(needle);
        case "ends_with": return text.endsWith(needle);
        case "not_ends_with": return !text.endsWith(needle);
        case "is": return text === needle;
        case "is_not": return text !== needle;
        default: return true;
      }
    }
    case "integer":
    case "float":
      if (typeof actual !== "number" || typeof value !== "number") return false;
      switch (op) {
        case "equals": return actual === value;
        case "not_equals": return actual !== value;
        case "greater_than": return actual > value;
        case "less_than": return actual < value;
        case "greater_than_or_equal": return actual >= value;
        case "less_than_or_equal": return actual <= value;
        default: return true;
      }
    case "date_absolute":
    case "date_range": {
      const seconds = actual instanceof Date ? Math.floor(actual.getTime() / 1000) : actual;
      if (typeof seconds !== "number") return false;
      if (type === "date_absolute") {
        if (op === "before") return unixSeconds !== undefined && seconds < unixSeconds;
        if (op === "after") return unixSeconds !== undefined && seconds > unixSeconds;
      } else if (op === "between") {
        if (!value || typeof value !== "object" || !("start" in value) || !("end" in value)) return false;
        const now = Date.now() / 1000;
        return seconds >= rangeEndpoint(value.start, now) && seconds <= rangeEndpoint(value.end, now);
      }
      return true;
    }
    case "enum":
      if (typeof actual !== "string") return false;
      if (op === "is") return actual === value;
      if (op === "is_not") return actual !== value;
      return true;
    case "string_list":
    case "enum_list": {
      const values = typeof actual === "string" ? [actual] : actual;
      if (!Array.isArray(values) || !values.every(v => typeof v === "string") || !Array.isArray(value)) return false;
      if (op === "is_any_of") return values.some(v => value.includes(v));
      if (op === "is_none_of") return values.every(v => !value.includes(v));
      return true;
    }
    default: return true;
  }
}

export function createPowerSearchConfig<const D extends readonly FieldDefinition[]>(
  definitions: D, configName = "PowerSearchConfig",
) {
  const config: PowerSearchConfig = { name: configName, fields: definitions.map(buildField) };
  function applyFilters<T extends InferData<D>>(filters: readonly PowerSearchFilter[], data: readonly T[]): T[] {
    return data.filter(row => filters.every(filter => matches(row, filter)));
  }
  return { config, applyFilters };
}

// A Native Shell function component sets up its bindings once per mount.
export const usePowerSearchConfig = createPowerSearchConfig;
