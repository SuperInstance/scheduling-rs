use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule};
use std::collections::VecDeque;

/// Precedence-constrained scheduling.
pub struct PrecedenceScheduler;

/// Precedence constraint: job index `before` must finish before job index
/// `after` starts.
#[derive(Debug, Clone)]
pub struct PrecedenceConstraint {
    pub before: usize,
    pub after: usize,
}

impl PrecedenceScheduler {
    /// An order of `0..n` that respects the constraints.
    pub fn topological_sort(
        n: usize,
        constraints: &[PrecedenceConstraint],
    ) -> Result<Vec<usize>, SchedulingError> {
        if n > MAX_NODES {
            return Err(SchedulingError::TooLarge);
        }
        let mut waiting = vec![0usize; n];
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); n];
        for c in constraints {
            let worst = c.before.max(c.after);
            if worst >= n {
                return Err(SchedulingError::Unknown(worst));
            }
            next[c.before].push(c.after);
            waiting[c.after] += 1;
        }
        let mut queue: VecDeque<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
        let mut order = Vec::with_capacity(n);
        while let Some(i) = queue.pop_front() {
            order.push(i);
            for &j in &next[i] {
                waiting[j] -= 1;
                if waiting[j] == 0 {
                    queue.push_back(j);
                }
            }
        }
        if order.len() == n {
            Ok(order)
        } else {
            Err(SchedulingError::Cycle)
        }
    }

    /// Runs the jobs in topological order on one machine.
    pub fn schedule(
        jobs: &[Job],
        constraints: &[PrecedenceConstraint],
    ) -> Result<Schedule, SchedulingError> {
        let order = Self::topological_sort(jobs.len(), constraints)?;
        crate::BranchAndBound::schedule_from_sequence(jobs, &order)
    }

    /// Whenever the machine is free it takes the shortest job whose
    /// predecessors are done, preferring released ones. A heuristic: it need
    /// not be optimal.
    pub fn schedule_spt_with_precedence(
        jobs: &[Job],
        constraints: &[PrecedenceConstraint],
    ) -> Result<Schedule, SchedulingError> {
        check::jobs(jobs.iter())?;
        Self::topological_sort(jobs.len(), constraints)?;
        let mut done = vec![false; jobs.len()];
        let mut order = Vec::with_capacity(jobs.len());
        let mut t: f64 = 0.0;
        while order.len() < jobs.len() {
            let next = (0..jobs.len())
                .filter(|&i| !done[i])
                .filter(|&i| constraints.iter().all(|c| c.after != i || done[c.before]))
                .map(|i| (jobs[i].release_date.unwrap_or(0.0).max(t), i))
                .min_by(|a, b| {
                    a.0.total_cmp(&b.0).then(
                        jobs[a.1]
                            .processing_time
                            .total_cmp(&jobs[b.1].processing_time),
                    )
                });
            let Some((start, i)) = next else {
                return Err(SchedulingError::Cycle);
            };
            t = start + jobs[i].processing_time;
            done[i] = true;
            order.push(i);
        }
        crate::BranchAndBound::schedule_from_sequence(jobs, &order)
    }

    /// Whether `sequence` holds each constrained pair in the right order.
    pub fn is_valid_sequence(sequence: &[usize], constraints: &[PrecedenceConstraint]) -> bool {
        let pos: std::collections::HashMap<usize, usize> =
            sequence.iter().enumerate().map(|(i, &j)| (j, i)).collect();
        constraints
            .iter()
            .all(|c| matches!((pos.get(&c.before), pos.get(&c.after)), (Some(a), Some(b)) if a < b))
    }
}

/// The most nodes `topological_sort` accepts.
const MAX_NODES: usize = 1_000_000;
