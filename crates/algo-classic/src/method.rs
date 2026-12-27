//! Algorithms that take what the user types.

use crate::{backtrack, dynamic, number, search, text};
use algo_steps::Legend;
use algo_steps::trace::{Recorder, Trace};

#[derive(Debug, Clone, Copy)]
pub struct Input {
    pub label: &'static str,
    /// An example to start with.
    pub value: &'static str,
    /// What is allowed.
    pub hint: &'static str,
}

/// The recorded steps and the result in a sentence, or what is wrong with the input.
pub(crate) type Outcome = Result<(Recorder, String), String>;

pub struct Method {
    pub id: &'static str,
    pub inputs: &'static [Input],
    pub(crate) legend: Legend,
    pub(crate) run: fn(&[&str]) -> Outcome,
}

impl Method {
    /// `values` belong to the inputs, in their order.
    pub fn run(&self, values: &[&str]) -> Result<Trace, String> {
        if values.len() != self.inputs.len() {
            return Err("输入的个数不对".to_string());
        }
        let (recorder, result) = (self.run)(values)?;
        Ok(recorder.finish(self.legend, result))
    }
}

const GROUPS: [&[Method]; 5] = [search::METHODS, text::METHODS, dynamic::METHODS, backtrack::METHODS, number::METHODS];

pub fn all() -> impl Iterator<Item = &'static Method> {
    GROUPS.into_iter().flatten()
}

pub fn find(id: &str) -> Option<&'static Method> {
    all().find(|m| m.id == id)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use algo_steps::trace::{Cell, Playback};
    use std::sync::Arc;

    /// Runs a method and checks what every trace must fulfill.
    pub fn run(id: &str, values: &[&str]) -> Trace {
        let trace = find(id).unwrap().run(values).unwrap_or_else(|e| panic!("{id} {values:?}: {e}"));
        for step in 0..trace.len() {
            for mark in trace.marks(step) {
                let cells = trace.panels[mark.panel as usize].cells.len();
                assert!(mark.from <= mark.to && mark.to as usize <= cells, "{id} {mark:?} of {cells}: {}", trace.note(step));
                assert!(trace.legend.iter().any(|(role, _)| *role == mark.role), "{id} does not explain {:?}", mark.role);
            }
        }
        trace
    }

    /// The cells of a panel at the end.
    pub fn end(trace: &Trace, panel: usize) -> Vec<Cell> {
        let mut p = Playback::new(Arc::new(trace.clone()));
        p.seek(usize::MAX);
        p.cells(panel).to_vec()
    }

    #[test]
    fn every_example_runs_and_plays_back_to_its_start() {
        for method in all() {
            let values: Vec<&str> = method.inputs.iter().map(|i| i.value).collect();
            let trace = Arc::new(run(method.id, &values));
            assert!(trace.len() > 3 && !trace.result.is_empty(), "{}", method.id);
            let mut p = Playback::new(trace.clone());
            p.seek(usize::MAX);
            p.seek(0);
            for (i, panel) in trace.panels.iter().enumerate() {
                assert_eq!(p.cells(i), panel.cells, "{}", method.id);
                assert!(panel.column_heads.is_empty() || panel.column_heads.len() == panel.columns, "{} {}", method.id, panel.title);
                assert!(panel.row_heads.is_empty() || panel.row_heads.len() == panel.rows(), "{} {}", method.id, panel.title);
            }
        }
    }

    #[test]
    fn nonsense_is_explained_and_does_not_panic() {
        for method in all() {
            for bad in ["", "x y z", "-1", "99999999999", "0", "1", "😀", "1 1 1 1 1 1 1 1"] {
                let values = vec![bad; method.inputs.len()];
                if let Err(e) = method.run(&values) {
                    assert!(!e.is_empty());
                }
            }
        }
        assert!(find("search.binary").unwrap().run(&["1 2"]).is_err());
    }
}
