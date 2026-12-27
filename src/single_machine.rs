use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule};
use crate::priority::{self, PriorityRule};

/// Single-machine scheduler using dispatching rules.
pub struct SingleMachineScheduler;

impl SingleMachineScheduler {
    /// Runs the jobs in the order `rule` gives. A job that is next but not yet
    /// released is waited for.
    pub fn schedule(jobs: &[Job], rule: PriorityRule) -> Result<Schedule, SchedulingError> {
        check::jobs(jobs.iter())?;
        crate::BranchAndBound::schedule_from_sequence(jobs, &priority::apply_rule(jobs, rule))
    }

    /// Completion time of each job when run in `order`, or `None` if `order`
    /// holds an index that is not a job.
    fn completions<'a>(jobs: &'a [Job], order: &[usize]) -> Option<Vec<(&'a Job, f64)>> {
        let mut t = 0.0_f64;
        order
            .iter()
            .map(|&i| {
                let job = jobs.get(i)?;
                t = t.max(job.release_date.unwrap_or(0.0)) + job.processing_time;
                Some((job, t))
            })
            .collect()
    }

    /// Sum of completion times for job indices in `order`. NaN if not known.
    pub fn total_completion_time(jobs: &[Job], order: &[usize]) -> f64 {
        Self::completions(jobs, order).map_or(f64::NAN, |c| c.iter().map(|x| x.1).sum())
    }

    /// Sum of weight times completion time. NaN if not known.
    pub fn total_weighted_completion_time(jobs: &[Job], order: &[usize]) -> f64 {
        Self::completions(jobs, order)
            .map_or(f64::NAN, |c| c.iter().map(|x| x.0.weight * x.1).sum())
    }

    /// The largest completion time minus due date, negative if all are early.
    /// 0 if no job has a due date. NaN if not known.
    pub fn max_lateness(jobs: &[Job], order: &[usize]) -> f64 {
        let Some(done) = Self::completions(jobs, order) else {
            return f64::NAN;
        };
        crate::job::largest(done.iter().filter_map(|(j, c)| j.due_date.map(|d| c - d)))
    }
}
