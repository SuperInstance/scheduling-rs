use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule};
use crate::priority::{self, PriorityRule};
use crate::BranchAndBound;

/// Single-machine due-date objectives. All three are optimal, and none
/// handles release dates.
pub struct DueDateScheduler;

/// The most jobs `minimize_total_tardiness` accepts.
pub const MAX_TARDINESS_JOBS: usize = 20;

impl DueDateScheduler {
    fn check(jobs: &[Job]) -> Result<(), SchedulingError> {
        check::jobs(jobs.iter())?;
        check::no_release_dates(jobs)
    }

    /// EDD order, which minimises the largest lateness.
    pub fn minimize_max_lateness(jobs: &[Job]) -> Result<Schedule, SchedulingError> {
        Self::check(jobs)?;
        BranchAndBound::schedule_from_sequence(jobs, &priority::apply_rule(jobs, PriorityRule::EDD))
    }

    /// Least total tardiness, by dynamic programming over sets of jobs. The
    /// problem is NP-hard, so more than [`MAX_TARDINESS_JOBS`] jobs is
    /// `TooLarge`.
    pub fn minimize_total_tardiness(jobs: &[Job]) -> Result<Schedule, SchedulingError> {
        Self::check(jobs)?;
        let n = jobs.len();
        if n > MAX_TARDINESS_JOBS {
            return Err(SchedulingError::TooLarge);
        }
        // For each set of jobs run first: the least tardiness, and the job run
        // last to reach it.
        let mut cost = vec![0.0_f64; 1 << n];
        let mut last = vec![0usize; 1 << n];
        for set in 1..1usize << n {
            let end: f64 = (0..n)
                .filter(|i| set & (1 << i) != 0)
                .map(|i| jobs[i].processing_time)
                .sum();
            let (best, job) = (0..n)
                .filter(|i| set & (1 << i) != 0)
                .map(|i| {
                    let late = jobs[i].due_date.map_or(0.0, |d| (end - d).max(0.0));
                    (cost[set & !(1 << i)] + late, i)
                })
                .fold((f64::INFINITY, 0), |a, b| if b.0 <= a.0 { b } else { a });
            cost[set] = best;
            last[set] = job;
        }
        let mut order = Vec::with_capacity(n);
        let mut set = (1usize << n) - 1;
        while set != 0 {
            order.push(last[set]);
            set &= !(1 << last[set]);
        }
        order.reverse();
        BranchAndBound::schedule_from_sequence(jobs, &order)
    }

    /// Fewest late jobs (Moore-Hodgson).
    pub fn minimize_num_tardy(jobs: &[Job]) -> Result<Schedule, SchedulingError> {
        Self::check(jobs)?;
        let mut on_time: Vec<usize> = Vec::new();
        let mut late: Vec<usize> = Vec::new();
        let mut total = 0.0;
        for i in priority::apply_rule(jobs, PriorityRule::EDD) {
            on_time.push(i);
            total += jobs[i].processing_time;
            // Only the new job can be late: the others finish as before.
            if jobs[i].due_date.is_some_and(|d| total > d + 1e-10) {
                let longest = (0..on_time.len())
                    .max_by(|&a, &b| {
                        jobs[on_time[a]]
                            .processing_time
                            .total_cmp(&jobs[on_time[b]].processing_time)
                    })
                    .unwrap_or(0);
                let out = on_time.remove(longest);
                total -= jobs[out].processing_time;
                late.push(out);
            }
        }
        on_time.append(&mut late);
        BranchAndBound::schedule_from_sequence(jobs, &on_time)
    }

    /// Number of jobs that finish after their due date.
    pub fn num_tardy(jobs: &[Job], schedule: &Schedule) -> usize {
        schedule
            .lateness(jobs)
            .filter(|&late| late > 1e-10 || late.is_nan())
            .count()
    }

    pub fn max_lateness(jobs: &[Job], schedule: &Schedule) -> f64 {
        schedule.max_lateness(jobs)
    }

    pub fn total_tardiness(jobs: &[Job], schedule: &Schedule) -> f64 {
        schedule.total_tardiness(jobs)
    }
}
