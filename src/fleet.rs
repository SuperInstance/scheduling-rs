use crate::check;
use crate::error::SchedulingError;
use crate::job::{Schedule, ScheduledJob};
use std::collections::HashMap;

/// A worker in the fleet.
#[derive(Debug, Clone)]
pub struct Worker {
    pub id: usize,
    pub capacity: f64,                // processing speed multiplier
    pub specializations: Vec<String>, // task types this worker can handle
}

/// A task to be assigned to a worker.
#[derive(Debug, Clone)]
pub struct FleetTask {
    pub id: usize,
    pub processing_time: f64,
    pub task_type: String,
    pub priority: f64,
    pub deadline: Option<f64>,
    pub dependencies: Vec<usize>, // task IDs that must complete first
}

/// Worker fleet scheduler: optimal task distribution across worker pools.
pub struct FleetScheduler;

impl FleetScheduler {
    /// Whenever choosing, takes the ready task with the highest priority (then
    /// the earliest deadline) and gives it to the compatible worker that would
    /// finish it first. A heuristic; deadlines are not guaranteed.
    ///
    /// A worker with no specializations takes any task.
    pub fn schedule(tasks: &[FleetTask], workers: &[Worker]) -> Result<Schedule, SchedulingError> {
        if !workers.is_empty() {
            check::machines(workers.len())?;
        }
        check::unique(tasks.iter().map(|t| t.id))?;
        for w in workers {
            if !(w.capacity.is_finite() && w.capacity > 0.0) {
                return Err(SchedulingError::InvalidValue);
            }
        }
        let index: HashMap<usize, usize> =
            tasks.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
        let mut compatible = Vec::with_capacity(tasks.len());
        for task in tasks {
            check::time(task.processing_time)?;
            if task.priority.is_nan() || task.deadline.is_some_and(f64::is_nan) {
                return Err(SchedulingError::InvalidValue);
            }
            if let Some(&d) = task.dependencies.iter().find(|d| !index.contains_key(d)) {
                return Err(SchedulingError::Unknown(d));
            }
            let able: Vec<usize> = (0..workers.len())
                .filter(|&w| {
                    let s = &workers[w].specializations;
                    s.is_empty() || s.contains(&task.task_type)
                })
                .collect();
            if able.is_empty() {
                return Err(SchedulingError::Infeasible(task.id));
            }
            compatible.push(able);
        }

        let mut free = vec![0.0_f64; workers.len()];
        let mut end: Vec<Option<f64>> = vec![None; tasks.len()];
        let mut schedule = Schedule::new(workers.len());
        for _ in 0..tasks.len() {
            let ready = (0..tasks.len())
                .filter(|&i| end[i].is_none())
                .filter_map(|i| {
                    let after = tasks[i]
                        .dependencies
                        .iter()
                        .try_fold(0.0_f64, |t, d| end[index[d]].map(|e| t.max(e)))?;
                    Some((i, after))
                })
                .min_by(|&(a, _), &(b, _)| {
                    let deadline = |i: usize| tasks[i].deadline.unwrap_or(f64::INFINITY);
                    tasks[b]
                        .priority
                        .total_cmp(&tasks[a].priority)
                        .then(deadline(a).total_cmp(&deadline(b)))
                });
            let Some((i, after)) = ready else {
                return Err(SchedulingError::Cycle);
            };
            let finish = |w: usize| {
                let start = free[w].max(after);
                (
                    start + tasks[i].processing_time / workers[w].capacity,
                    start,
                    w,
                )
            };
            let Some((stop, start, worker)) = compatible[i]
                .iter()
                .map(|&w| finish(w))
                .min_by(|a, b| a.0.total_cmp(&b.0))
            else {
                return Err(SchedulingError::Infeasible(tasks[i].id));
            };
            schedule.scheduled_jobs.push(ScheduledJob {
                job_id: tasks[i].id,
                start_time: start,
                end_time: stop,
                machine: worker,
            });
            free[worker] = stop;
            end[i] = Some(stop);
        }
        check::finished(schedule)
    }

    /// Compute worker utilization (fraction of makespan each worker is busy).
    pub fn worker_utilization(schedule: &Schedule) -> Vec<f64> {
        let makespan = schedule.makespan();
        if makespan <= 0.0 {
            return vec![0.0; schedule.num_machines.min(check::MAX_MACHINES)];
        }

        let mut busy_time = vec![0.0_f64; schedule.num_machines.min(check::MAX_MACHINES)];
        for sj in &schedule.scheduled_jobs {
            if let Some(b) = busy_time.get_mut(sj.machine) {
                *b += sj.end_time - sj.start_time;
            }
        }

        busy_time.iter().map(|&b| b / makespan).collect()
    }

    /// Compute load balance: standard deviation of worker loads.
    pub fn load_balance(schedule: &Schedule) -> f64 {
        let mut busy_time = vec![0.0_f64; schedule.num_machines.min(check::MAX_MACHINES)];
        for sj in &schedule.scheduled_jobs {
            if let Some(b) = busy_time.get_mut(sj.machine) {
                *b += sj.end_time - sj.start_time;
            }
        }

        if busy_time.is_empty() {
            return 0.0;
        }

        let mean: f64 = busy_time.iter().sum::<f64>() / busy_time.len() as f64;
        let variance: f64 =
            busy_time.iter().map(|&b| (b - mean).powi(2)).sum::<f64>() / busy_time.len() as f64;
        variance.sqrt()
    }
}
