use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule, ScheduledJob};
use crate::priority::{self, PriorityRule};

/// Exact optimisers for small problems.
pub struct BranchAndBound;

/// The most search steps the makespan search takes before it gives up.
const STEPS: u64 = 20_000_000;
/// The most jobs the makespan search accepts.
const MAX_JOBS: usize = 1000;

impl BranchAndBound {
    /// The order of job indices with the least total weighted completion time
    /// on one machine. Without release dates this is exactly WSPT order
    /// (Smith, 1956), so no search is needed.
    pub fn optimize_twct(jobs: &[Job]) -> Result<Vec<usize>, SchedulingError> {
        check::jobs(jobs.iter())?;
        check::no_release_dates(jobs)?;
        Ok(priority::apply_rule(jobs, PriorityRule::WSPT))
    }

    /// A schedule with the least makespan on `m` identical machines. Returns
    /// `TooLarge` if it cannot prove one within its step limit.
    pub fn optimize_makespan_parallel(jobs: &[Job], m: usize) -> Result<Schedule, SchedulingError> {
        check::machines(m)?;
        check::jobs(jobs.iter())?;
        check::no_release_dates(jobs)?;
        if jobs.len() > MAX_JOBS {
            return Err(SchedulingError::TooLarge);
        }
        let order = priority::apply_rule(jobs, PriorityRule::LPT);
        let times: Vec<f64> = order.iter().map(|&i| jobs[i].processing_time).collect();
        let used = m.min(jobs.len()).max(1);
        let total: f64 = times.iter().sum();
        let mut search = Search {
            bound: (total / used as f64).max(times.first().copied().unwrap_or(0.0)),
            times,
            loads: vec![0.0; used],
            current: vec![0; jobs.len()],
            best: vec![0; jobs.len()],
            best_makespan: f64::INFINITY,
            steps: 0,
        };
        search.place(0, 0.0);
        if search.steps > STEPS {
            return Err(SchedulingError::TooLarge);
        }

        let mut schedule = Schedule::new(m);
        let mut free = vec![0.0_f64; used];
        for (&i, &machine) in order.iter().zip(&search.best) {
            let start = free[machine];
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

    /// Runs the job indices in `sequence` on one machine.
    pub fn schedule_from_sequence(
        jobs: &[Job],
        sequence: &[usize],
    ) -> Result<Schedule, SchedulingError> {
        check::jobs(jobs.iter())?;
        check::unique(sequence.iter().copied())?;
        let mut schedule = Schedule::new(1);
        let mut t: f64 = 0.0;
        for &i in sequence {
            let job = jobs.get(i).ok_or(SchedulingError::Unknown(i))?;
            let start = t.max(job.release_date.unwrap_or(0.0));
            t = start + job.processing_time;
            schedule.scheduled_jobs.push(ScheduledJob {
                job_id: job.id,
                start_time: start,
                end_time: t,
                machine: 0,
            });
        }
        check::finished(schedule)
    }
}

struct Search {
    /// Processing times, longest first.
    times: Vec<f64>,
    loads: Vec<f64>,
    current: Vec<usize>,
    best: Vec<usize>,
    best_makespan: f64,
    /// No schedule is shorter than this.
    bound: f64,
    steps: u64,
}

impl Search {
    fn place(&mut self, job: usize, makespan: f64) {
        self.steps += 1;
        if self.steps > STEPS || makespan >= self.best_makespan || self.best_makespan <= self.bound
        {
            return;
        }
        if job == self.times.len() {
            self.best_makespan = makespan;
            self.best.clone_from(&self.current);
            return;
        }
        let mut order: Vec<usize> = (0..self.loads.len()).collect();
        order.sort_by(|&a, &b| self.loads[a].total_cmp(&self.loads[b]));
        // Machines with equal loads are interchangeable.
        order.dedup_by(|a, b| self.loads[*a] == self.loads[*b]);
        for machine in order {
            let old = self.loads[machine];
            self.loads[machine] = old + self.times[job];
            self.current[job] = machine;
            self.place(job + 1, makespan.max(self.loads[machine]));
            self.loads[machine] = old;
        }
    }
}
