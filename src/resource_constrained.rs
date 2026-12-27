use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule, ScheduledJob};
use crate::precedence::{PrecedenceConstraint, PrecedenceScheduler};
use std::collections::BTreeMap;

/// A renewable resource: what a job takes is free again when the job ends.
#[derive(Debug, Clone)]
pub struct Resource {
    pub id: usize,
    pub capacity: f64,
}

#[derive(Debug, Clone)]
pub struct ResourceJob {
    pub job: Job,
    pub resource_requirements: Vec<(usize, f64)>, // (resource_id, amount)
}

/// Resource-constrained scheduling.
pub struct ResourceConstrainedScheduler;

impl ResourceConstrainedScheduler {
    /// Serial schedule generation: takes the shortest job whose predecessors
    /// are placed and puts it at the earliest time with enough of every
    /// resource. A heuristic: it need not be optimal. All jobs are reported on
    /// machine 0, although they may overlap.
    pub fn schedule(
        jobs: &[ResourceJob],
        resources: &[Resource],
        precedence: &[(usize, usize)], // (before, after) job indices
    ) -> Result<Schedule, SchedulingError> {
        check::jobs(jobs.iter().map(|r| &r.job))?;
        check::unique(resources.iter().map(|r| r.id))?;
        let mut capacity = BTreeMap::new();
        for r in resources {
            check::time(r.capacity)?;
            capacity.insert(r.id, r.capacity);
        }
        // What each job needs, with repeated resources added up.
        let mut needs = Vec::with_capacity(jobs.len());
        for r in jobs {
            let mut need = BTreeMap::new();
            for &(id, amount) in &r.resource_requirements {
                check::time(amount)?;
                *need.entry(id).or_insert(0.0) += amount;
            }
            for (id, &amount) in &need {
                let have = capacity.get(id).ok_or(SchedulingError::Unknown(*id))?;
                if amount > have + tolerance(*have) {
                    return Err(SchedulingError::Infeasible(r.job.id));
                }
            }
            needs.push(need);
        }
        let constraints: Vec<_> = precedence
            .iter()
            .map(|&(before, after)| PrecedenceConstraint { before, after })
            .collect();
        PrecedenceScheduler::topological_sort(jobs.len(), &constraints)?;

        // (start, end, job) of the jobs placed so far.
        let mut placed: Vec<(f64, f64, usize)> = Vec::new();
        let mut end = vec![None; jobs.len()];
        let mut schedule = Schedule::new(1);
        while placed.len() < jobs.len() {
            let next = (0..jobs.len())
                .filter(|&i| end[i].is_none())
                .filter(|&i| precedence.iter().all(|&(b, a)| a != i || end[b].is_some()))
                .min_by(|&a, &b| {
                    jobs[a]
                        .job
                        .processing_time
                        .total_cmp(&jobs[b].job.processing_time)
                });
            let Some(i) = next else {
                return Err(SchedulingError::Cycle);
            };
            let length = jobs[i].job.processing_time;
            let earliest = precedence
                .iter()
                .filter(|&&(_, a)| a == i)
                .filter_map(|&(b, _)| end[b])
                .fold(jobs[i].job.release_date.unwrap_or(0.0), f64::max);
            // Usage only falls when a job ends, so only those times and
            // `earliest` can be the first feasible start.
            let mut starts: Vec<f64> = placed
                .iter()
                .map(|p| p.1)
                .filter(|&t| t > earliest)
                .collect();
            starts.push(earliest);
            starts.sort_by(f64::total_cmp);
            let fits = |start: f64| {
                // Usage only rises when a job starts.
                let points = placed
                    .iter()
                    .map(|p| p.0)
                    .filter(|&t| t > start && t < start + length);
                std::iter::once(start).chain(points).all(|t| {
                    needs[i].iter().all(|(id, &amount)| {
                        let used: f64 = placed
                            .iter()
                            .filter(|p| p.0 <= t && t < p.1)
                            .filter_map(|p| needs[p.2].get(id))
                            .sum();
                        used + amount <= capacity[id] + tolerance(capacity[id])
                    })
                })
            };
            // A job of no length holds nothing.
            let start = starts
                .into_iter()
                .find(|&t| length == 0.0 || fits(t))
                .ok_or(SchedulingError::Infeasible(jobs[i].job.id))?;
            placed.push((start, start + length, i));
            end[i] = Some(start + length);
            schedule.scheduled_jobs.push(ScheduledJob {
                job_id: jobs[i].job.id,
                start_time: start,
                end_time: start + length,
                machine: 0,
            });
        }
        check::finished(schedule)
    }
}

/// Room for rounding in sums such as 0.1 + 0.2.
fn tolerance(capacity: f64) -> f64 {
    capacity * 1e-12
}
