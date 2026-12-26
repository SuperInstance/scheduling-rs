use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// A job to be scheduled.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: usize,
    pub processing_time: f64,
    pub weight: f64,
    pub due_date: Option<f64>,
    pub release_date: Option<f64>,
    /// Carried along; no scheduler here reads it.
    pub deadline: Option<f64>,
}

impl Job {
    pub fn new(id: usize, processing_time: f64) -> Self {
        Self {
            id,
            processing_time,
            weight: 1.0,
            due_date: None,
            release_date: None,
            deadline: None,
        }
    }

    pub fn with_weight(mut self, w: f64) -> Self {
        self.weight = w;
        self
    }

    pub fn with_due_date(mut self, d: f64) -> Self {
        self.due_date = Some(d);
        self
    }

    pub fn with_release_date(mut self, r: f64) -> Self {
        self.release_date = Some(r);
        self
    }

    pub fn with_deadline(mut self, d: f64) -> Self {
        self.deadline = Some(d);
        self
    }
}

/// A job that has been placed in a schedule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub job_id: usize,
    pub start_time: f64,
    pub end_time: f64,
    pub machine: usize,
}

/// A complete schedule across one or more machines.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub scheduled_jobs: Vec<ScheduledJob>,
    pub num_machines: usize,
}

impl Schedule {
    pub fn new(num_machines: usize) -> Self {
        Self {
            scheduled_jobs: Vec::new(),
            num_machines,
        }
    }

    /// The latest end. NaN if any end is NaN.
    pub fn makespan(&self) -> f64 {
        self.scheduled_jobs
            .iter()
            .map(|j| j.end_time)
            .fold(0.0, |a, x| {
                if x.is_nan() || a.is_nan() {
                    f64::NAN
                } else {
                    a.max(x)
                }
            })
    }

    /// When each job finishes: the latest end among its entries.
    pub(crate) fn completions(&self) -> BTreeMap<usize, f64> {
        let mut done = BTreeMap::new();
        for s in &self.scheduled_jobs {
            let end = done.entry(s.job_id).or_insert(s.end_time);
            if s.end_time.is_nan() || s.end_time > *end {
                *end = s.end_time;
            }
        }
        done
    }

    /// Sum over jobs of their completion times.
    pub fn total_completion_time(&self) -> f64 {
        self.completions().values().sum()
    }

    /// Sum of weight times completion. NaN if a scheduled job is not in `jobs`.
    pub fn total_weighted_completion_time(&self, jobs: &[Job]) -> f64 {
        let weight: HashMap<usize, f64> = jobs.iter().map(|j| (j.id, j.weight)).collect();
        self.completions()
            .iter()
            .map(|(id, end)| end * weight.get(id).copied().unwrap_or(f64::NAN))
            .sum()
    }

    /// Completion minus due date of each scheduled job that has a due date.
    pub(crate) fn lateness<'a>(&self, jobs: &'a [Job]) -> impl Iterator<Item = f64> + 'a {
        let due: HashMap<usize, f64> = jobs
            .iter()
            .filter_map(|j| j.due_date.map(|d| (j.id, d)))
            .collect();
        self.completions()
            .into_iter()
            .filter_map(move |(id, end)| due.get(&id).map(|d| end - d))
    }

    /// The largest lateness, negative if every job is early. 0 if no scheduled
    /// job has a due date. NaN if not known.
    pub fn max_lateness(&self, jobs: &[Job]) -> f64 {
        largest(self.lateness(jobs))
    }

    /// Sum of the positive latenesses. NaN if not known.
    pub fn total_tardiness(&self, jobs: &[Job]) -> f64 {
        self.lateness(jobs)
            .map(|l| if l.is_nan() { l } else { l.max(0.0) })
            .sum()
    }

    pub fn job_order(&self) -> Vec<usize> {
        let mut jobs: Vec<_> = self.scheduled_jobs.clone();
        jobs.sort_by(|a, b| a.start_time.total_cmp(&b.start_time));
        jobs.iter().map(|j| j.job_id).collect()
    }
}

/// The largest of the values, NaN if any is NaN, 0 if there are none.
pub(crate) fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values
        .reduce(|a, b| {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else {
                a.max(b)
            }
        })
        .unwrap_or(0.0)
}
