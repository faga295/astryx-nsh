use super::{PowerSearchChangeType as Kind, PowerSearchFilter as Filter};

#[derive(Clone, Debug, PartialEq)]
enum Edit {
    Add(Filter),
    Replace(Filter, Filter),
    Remove(Vec<Filter>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Draft {
    initial: Vec<Filter>,
    pub(super) rows: Vec<Filter>,
    edits: Vec<Edit>,
}

fn same(a: &Filter, b: &Filter) -> bool {
    a.field == b.field
        && a.operator == b.operator
        && a.value == b.value
        && a.is_read_only.unwrap_or(false) == b.is_read_only.unwrap_or(false)
}

impl Draft {
    pub(super) fn new(rows: Vec<Filter>) -> Self {
        Self {
            initial: rows.clone(),
            rows,
            edits: vec![],
        }
    }

    pub(super) fn dirty(&self) -> bool {
        self.initial.len() != self.rows.len()
            || !self.initial.iter().zip(&self.rows).all(|(a, b)| same(a, b))
    }

    pub(super) fn add(&mut self, filter: Filter) {
        self.edits.push(Edit::Add(filter.clone()));
        self.rows.push(filter);
    }

    pub(super) fn edit(&mut self, index: usize, filter: Filter) {
        if let Some(current) = self
            .rows
            .get_mut(index)
            .filter(|f| f.is_read_only != Some(true))
        {
            let original = std::mem::replace(current, filter.clone());
            self.edits.push(Edit::Replace(original, filter));
        }
    }

    pub(super) fn remove(&mut self, index: usize) {
        if self
            .rows
            .get(index)
            .is_some_and(|f| f.is_read_only != Some(true))
        {
            self.edits.push(Edit::Remove(vec![self.rows.remove(index)]));
        }
    }

    pub(super) fn clear_editable(&mut self) {
        let (kept, removed) = std::mem::take(&mut self.rows)
            .into_iter()
            .partition(|f| f.is_read_only == Some(true));
        self.rows = kept;
        if !removed.is_empty() {
            self.edits.push(Edit::Remove(removed));
        }
    }

    pub(super) fn replay(
        self,
        mut current: Vec<Filter>,
        mut report: impl FnMut(Vec<Filter>, Kind, usize),
    ) {
        if !self.dirty() {
            return;
        }
        for edit in self.edits {
            let (kind, index) = match edit {
                Edit::Add(filter) => {
                    let index = current.len();
                    current.push(filter);
                    (Kind::Add, index)
                }
                Edit::Replace(original, filter) => {
                    let Some(index) = current.iter().position(|f| same(f, &original)) else {
                        continue;
                    };
                    current[index] = filter;
                    (Kind::Edit, index)
                }
                Edit::Remove(mut removed) => {
                    let mut first = None;
                    let mut index = 0;
                    current.retain(|f| {
                        let found = removed.iter().position(|item| same(item, f));
                        if let Some(i) = found {
                            removed.remove(i);
                            first.get_or_insert(index);
                        }
                        index += 1;
                        found.is_none()
                    });
                    let Some(index) = first else { continue };
                    (Kind::Remove, index)
                }
            };
            report(current.clone(), kind, index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PowerSearchFilterValue;
    use serde_json::json;

    fn filter(value: &str, locked: Option<bool>) -> Filter {
        Filter {
            field: "name".into(),
            operator: "contains".into(),
            value: PowerSearchFilterValue(json!({"type":"string","value":value})),
            is_read_only: locked,
        }
    }

    #[test]
    fn replay_matches_clones_and_removes_only_the_draft_multiplicity() {
        let a = filter("A", None);
        let b = filter("B", Some(false));
        let kept = filter("fixed", Some(true));
        let mut draft = Draft::new(vec![a.clone(), a.clone(), b.clone(), kept.clone()]);
        draft.edit(2, filter("C", None));
        draft.clear_editable();
        let latest = vec![
            kept.clone(),
            filter("B", None),
            a.clone(),
            a.clone(),
            a.clone(),
        ];
        let mut calls = vec![];
        draft.replay(latest, |rows, kind, index| calls.push((rows, kind, index)));
        assert_eq!(calls.len(), 2);
        assert_eq!((calls[0].1, calls[0].2), (Kind::Edit, 1));
        assert_eq!(calls[0].0[1], filter("C", None));
        assert_eq!(calls[1], (vec![kept, a], Kind::Remove, 1));
    }

    #[test]
    fn undoing_all_edits_is_silent_and_missing_targets_are_skipped() {
        let a = filter("A", None);
        let mut draft = Draft::new(vec![a.clone()]);
        draft.add(filter("B", None));
        draft.remove(1);
        assert!(!draft.dirty());
        draft.clone().replay(vec![], |_, _, _| {
            panic!("a net-zero draft must stay silent")
        });
        draft.remove(0);
        draft.add(filter("C", None));
        let mut calls = vec![];
        draft.replay(vec![filter("A", Some(true))], |rows, kind, index| {
            calls.push((rows, kind, index))
        });
        assert_eq!(
            calls,
            vec![
                (
                    vec![filter("A", Some(true)), filter("B", None)],
                    Kind::Add,
                    1
                ),
                (vec![filter("A", Some(true))], Kind::Remove, 1),
                (
                    vec![filter("A", Some(true)), filter("C", None)],
                    Kind::Add,
                    1
                ),
            ]
        );
    }
}
