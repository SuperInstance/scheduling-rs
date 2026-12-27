use crate::job::Job;
use serde::{Deserialize, Serialize};

/// Priority dispatching rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriorityRule {
    /// Shortest Processing Time first.
    SPT,
    /// Earliest Due Date first.
    EDD,
    /// Weighted Shortest Processing Time (p_j / w_j).
    WSPT,
    /// Longest Processing Time first.
    LPT,
    /// First Come First Served: by release date, then by ID.
    FCFS,
}

/// Smallest first; the second number breaks ties.
pub(crate) fn key(jobs: &[Job], rule: PriorityRule, i: usize) -> (f64, usize) {
    let j = &jobs[i];
    match rule {
        PriorityRule::SPT => (j.processing_time, i),
        PriorityRule::EDD => (j.due_date.unwrap_or(f64::INFINITY), i),
        PriorityRule::WSPT => (j.processing_time / j.weight, i),
        PriorityRule::LPT => (-j.processing_time, i),
        PriorityRule::FCFS => (j.release_date.unwrap_or(0.0), j.id),
    }
}

/// The order of job indices under a rule, ignoring release dates for every rule
/// but FCFS.
pub fn apply_rule(jobs: &[Job], rule: PriorityRule) -> Vec<usize> {
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (key(jobs, rule, a), key(jobs, rule, b));
        x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))
    });
    order
}
