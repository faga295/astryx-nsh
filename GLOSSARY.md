# Astryx Checkbox

Language for controlled checkbox changes and asynchronous actions.

## Language

**Controlled value**:
The checked, unchecked, or indeterminate value owned by the application.
_Avoid_: saved value

**Optimistic value**:
The checkbox value displayed for a requested change while its **Action group**
remains unsettled; it can differ from the **Controlled value**.
_Avoid_: committed value

**Action group**:
Overlapping checkbox change actions that share the latest **Optimistic value**
until all have settled, after which the current **Controlled value** is displayed.
_Avoid_: latest action

**Change lifecycle**:
A checkbox change from activation through its change callback and any permitted
action, including cancellation and participation in an **Action group**.
_Avoid_: toggle
