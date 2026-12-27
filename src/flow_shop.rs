use crate::check;
use crate::error::SchedulingError;
use crate::job::{Schedule, ScheduledJob};
use std::collections::HashMap;

/// A job for 2-machine flow shop: each job has processing times on machine A and machine B.
#[derive(Debug, Clone)]
pub struct FlowShopJob {
    pub id: usize,
    pub time_a: f64,
    pub time_b: f64,
}

/// Johnson's algorithm for the 2-machine flow shop problem (F2 || C_max).
pub struct JohnsonAlgorithm;

impl JohnsonAlgorithm {
    fn check(jobs: &[FlowShopJob]) -> Result<(), SchedulingError> {
        for j in jobs {
            check::time(j.time_a)?;
            check::time(j.time_b)?;
        }
        check::unique(jobs.iter().map(|j| j.id))
    }

    /// The job ids in an order with the least makespan (Johnson, 1954).
    pub fn sequence(jobs: &[FlowShopJob]) -> Result<Vec<usize>, SchedulingError> {
        Self::check(jobs)?;
        // Jobs quicker on A go first, shortest A first; the rest go last,
        // longest B first.
        let (mut front, mut back): (Vec<_>, Vec<_>) =
            jobs.iter().partition(|j| j.time_a <= j.time_b);
        front.sort_by(|a, b| a.time_a.total_cmp(&b.time_a));
        back.sort_by(|a, b| b.time_b.total_cmp(&a.time_b));
        Ok(front.iter().chain(&back).map(|j| j.id).collect())
    }

    /// The makespan of running the job ids in `sequence`. NaN if an id is not
    /// a job or a time is not valid.
    pub fn makespan(jobs: &[FlowShopJob], sequence: &[usize]) -> f64 {
        if Self::check(jobs).is_err() {
            return f64::NAN;
        }
        let by_id: HashMap<usize, &FlowShopJob> = jobs.iter().map(|j| (j.id, j)).collect();
        let mut time_a: f64 = 0.0;
        let mut time_b: f64 = 0.0;
        for id in sequence {
            let Some(job) = by_id.get(id) else {
                return f64::NAN;
            };
            time_a += job.time_a;
            time_b = time_b.max(time_a) + job.time_b;
        }
        time_b
    }

    /// The Johnson schedule: machine 0 is A, machine 1 is B.
    pub fn schedule(jobs: &[FlowShopJob]) -> Result<Schedule, SchedulingError> {
        let by_id: HashMap<usize, &FlowShopJob> = jobs.iter().map(|j| (j.id, j)).collect();
        let mut schedule = Schedule::new(2);
        let mut time_a: f64 = 0.0;
        let mut time_b: f64 = 0.0;
        for id in Self::sequence(jobs)? {
            let job = by_id.get(&id).ok_or(SchedulingError::Unknown(id))?;
            let start_a = time_a;
            time_a += job.time_a;
            let start_b = time_b.max(time_a);
            time_b = start_b + job.time_b;
            for (start_time, end_time, machine) in [(start_a, time_a, 0), (start_b, time_b, 1)] {
                schedule.scheduled_jobs.push(ScheduledJob {
                    job_id: id,
                    start_time,
                    end_time,
                    machine,
                });
            }
        }
        check::finished(schedule)
    }
}
