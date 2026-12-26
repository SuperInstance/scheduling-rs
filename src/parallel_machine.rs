use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule, ScheduledJob};
use crate::priority::{self, PriorityRule};

/// Identical parallel-machine scheduler.
pub struct ParallelMachineScheduler;

impl ParallelMachineScheduler {
    /// List scheduling: each job, in the order `rule` gives, goes to the machine
    /// that is free first.
    pub fn schedule(
        jobs: &[Job],
        m: usize,
        rule: PriorityRule,
    ) -> Result<Schedule, SchedulingError> {
        check::machines(m)?;
        check::jobs(jobs.iter())?;
        let mut schedule = Schedule::new(m);
        // Machines beyond the number of jobs are never needed.
        let mut free = vec![0.0_f64; m.min(jobs.len().max(1))];
        for i in priority::apply_rule(jobs, rule) {
            let mut machine = 0;
            for k in 1..free.len() {
                if free[k] < free[machine] {
                    machine = k;
                }
            }
            let start = free[machine].max(jobs[i].release_date.unwrap_or(0.0));
            free[machine] = start + jobs[i].processing_time;
            schedule.scheduled_jobs.push(ScheduledJob {
                job_id: jobs[i].id,
                start_time: start,
                end_time: free[machine],
                machine,
            });
        }
        check::finished(schedule)
    }

    /// No schedule can finish before this. NaN if `m` is 0 or a time is not
    /// finite.
    pub fn makespan_lower_bound(jobs: &[Job], m: usize) -> f64 {
        if m == 0 || jobs.iter().any(|j| check::time(j.processing_time).is_err()) {
            return f64::NAN;
        }
        let longest = jobs.iter().map(|j| j.processing_time).fold(0.0, f64::max);
        let total: f64 = jobs.iter().map(|j| j.processing_time).sum();
        longest.max(total / m as f64)
    }

    pub fn schedule_lpt(jobs: &[Job], m: usize) -> Result<Schedule, SchedulingError> {
        Self::schedule(jobs, m, PriorityRule::LPT)
    }

    pub fn schedule_spt(jobs: &[Job], m: usize) -> Result<Schedule, SchedulingError> {
        Self::schedule(jobs, m, PriorityRule::SPT)
    }
}
