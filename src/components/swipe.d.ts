export interface SwipeActivateEvent<Id extends string = string> {
  id: Id;
  itemKey?: string | number | null;
}

export interface SwipeAction<Id extends string = string> {
  id: Id;
  label: string;
  icon?: JSX.Element | null;
  onActivate: (event: SwipeActivateEvent<Id>) => void;
  isDisabled?: boolean;
  variant?: ItemSwipeActionVariant;
  hasRemoval?: boolean;
}

export interface CreateSwipeOptions<Id extends string = string> {
  leading?: ReadonlyArray<SwipeAction<Id>>;
  trailing?: ReadonlyArray<SwipeAction<Id>>;
  swipeBehavior?: ItemSwipeBehavior;
}

export declare function createSwipe<const Id extends string>(options: CreateSwipeOptions<Id>): Swipe<Id>;
