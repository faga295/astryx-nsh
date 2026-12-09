import { computed, locale, signal, Text, View } from "nsh";
import { DatePicker, TimeField } from "nsh/base";
import { Button, Icon, IconButton, MultiSelector, NumberInput, Popover, proportional, Selector,
  TextInput, Tokenizer, type PowerSearchConfig, type PowerSearchOperatorValue } from "astryx-nsh/native";
import type { TableColumn } from "./column-widths";
import { resolveFilterOperator, type TableFilterState, type TableFilterValue } from "./filter-state";

export type TableFilterVariant = "popover" | "inline" | "inline-compact";
export interface UseTableFilteringConfig {
  filters: TableFilterState;
  onFilterChange: (columnKey: string, value: TableFilterValue | null) => void;
  variant?: TableFilterVariant;
  searchConfig: PowerSearchConfig;
}

const local = (en: string, zh: string) => locale().startsWith("zh") ? zh : en;
const tagSource = {
  bootstrap: () => [],
  search: (query: string) => query.trim() ? [{ id: query.trim(), label: query.trim() }] : [],
};

interface ControlProps {
  label: string;
  operator: PowerSearchOperatorValue;
  value: TableFilterValue | null;
  inline: boolean;
  change: (value: TableFilterValue | null) => void;
}

function FilterControl(props: ControlProps) {
  const stringValue = computed(() => typeof props.value === "string" ? props.value : "");
  const list = computed(() => Array.isArray(props.value) ? props.value : []);
  const size = props.inline ? "sm" : "md";
  switch (props.operator.type) {
    case "string":
      return <TextInput label={props.label} isLabelHidden placeholder={props.label} size={size}
        value={stringValue()} hasClear={props.inline} onChange={text => props.change(text || null)} />;
    case "integer": case "float":
      return <NumberInput label={props.label} isLabelHidden placeholder={props.label} size={size}
        min={typeof props.operator.minValue === "number" ? props.operator.minValue : null}
        max={typeof props.operator.maxValue === "number" ? props.operator.maxValue : null}
        isLive step={props.operator.type === "integer" ? 1 : null}
        value={typeof props.value === "number" ? props.value : null} hasClear={props.inline} onChange={props.change} />;
    case "enum":
      return <Selector label={props.label} isLabelHidden size={size} hasClear={props.inline}
        placeholder={local("All", "全部")} options={props.operator.values ?? []}
        value={stringValue() || null} onChange={value => props.change(value || null)} />;
    case "enum_list":
      return <MultiSelector label={props.label} isLabelHidden size={size} hasClear={props.inline}
        placeholder={local("All", "全部")} options={props.operator.values ?? []}
        value={list()} onChange={items => props.change(items.length ? items : null)} />;
    case "string_list": case "entity_list":
      return <Tokenizer label={props.label} isLabelHidden size={size} hasClear={props.inline}
        searchSource={props.operator.searchSource ?? tagSource} value={list().map(id => ({ id, label: id }))}
        onChange={items => props.change(items.length ? items.map(item => item.id) : null)} />;
    case "date_absolute":
      return <DatePicker accessibilityLabel={props.label} value={stringValue() || null}
        cleanable={props.inline} clearButton={<Icon icon="close" size="sm" color="primary" />}
        clearButtonStyle={{width: 28, height: 28, alignItems: "center", justifyContent: "center"}}
        clearButtonAccessibilityLabel={local("Clear ", "清除 ") + props.label}
        popupClass="p-2 rounded-md bg-popover border border-border" calendarStyle={{width: 252}}
        itemClass="items-center justify-center h-8 rounded data-selected:bg-accent"
        trigger={<View class="flex-row items-center gap-1 p-1"><Icon icon="calendar" size="sm" />
          <Text>{stringValue() || props.label}</Text></View>}
        onChange={({value}) => props.change(typeof value === "string" ? value : null)} />;
    case "time":
      return <View class="flex-row items-center">
        <TimeField accessibilityLabel={props.label} hourCycle="h12" precision="minute" value={stringValue() || "00:00"}
          onChange={({value}) => props.change(value || null)} />
        {props.inline && stringValue() ? <IconButton size="sm" variant="ghost" label={local("Clear", "清除")}
          icon={<Icon icon="close" />} onClick={() => props.change(null)} /> : null}
      </View>;
    default:
      return null;
  }
}

function FilterSlot(props: {
  config: UseTableFilteringConfig; columnKey: string; header: string; operator: PowerSearchOperatorValue;
  inline: boolean;
}) {
  const config = props.config;
  const label = computed(() => local("Filter ", "筛选 ") + props.header);
  const value = computed(() => config.filters[props.columnKey] ?? null);
  const change = (next: TableFilterValue | null) => config.onFilterChange(props.columnKey, next);
  if (props.inline) return <FilterControl label={label()} operator={props.operator}
    inline value={value()} change={change} />;
  const open = signal(false);
  const draft = signal<TableFilterValue | null>(null);
  const setOpen = (next: boolean) => {
    if (next) draft.set(value());
    open.set(next);
  };
  const commit = (next: TableFilterValue | null) => { change(next); open.set(false); };
  return <Popover label={label()} placement="below" alignment="start" isOpen={open()}
    onOpenChange={setOpen} content={<View class="gap-2" style={{width: 240}}>
      <FilterControl label={label()} operator={props.operator} inline={false} value={draft()} change={draft.set} />
      <View class="flex-row justify-between">
        <Button label={local("Reset", "重置")} variant="ghost" size="sm" onClick={() => commit(null)} />
        <Button label={local("Apply", "应用")} variant="primary" size="sm" onClick={() => commit(draft())} />
      </View>
    </View>}>
    <IconButton label={label()} variant="ghost" size="sm"
      icon={<Icon icon="funnel" size="xsm" color={value() == null ? "secondary" : "accent"} />} />
  </Popover>;
}

/** Add controlled filters to the header; the caller decides which rows to show. */
export function useTableFiltering<T extends Record<string, unknown> = Record<string, unknown>>(config: UseTableFilteringConfig) {
  const isInline = computed(() => (config.variant ?? "popover") !== "popover");
  const transform = computed(() => {
    const inline = isInline();
    const searchConfig = config.searchConfig;
    return (columns: TableColumn<T>[]): TableColumn<T>[] =>
      columns.map(col => {
        const operator = col.filter && resolveFilterOperator(col.filter, searchConfig)?.operator.value;
        const header = typeof col.header === "string" ? col.header : col.key;
        if (!inline && !operator) return col;
        const slot = inline ? "renderHeaderBelow" : "renderHeaderAfter";
        const previous = col[slot];
        return {
          ...col,
          width: inline && col.filter != null && col.width == null ? proportional(1) : col.width,
          [slot]: (key: string) => <>
            {previous?.(key)}
            {operator ? <FilterSlot config={config} columnKey={col.key} header={header} operator={operator} inline={inline} />
              : <View accessibilityElementsHidden style={{height: config.variant === "inline-compact" ? 28 : 32}} />}
          </>,
        };
      });
  });
  return { get transformColumns() { return transform(); } };
}
