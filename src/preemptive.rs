use crate::check;
use crate::error::SchedulingError;
use crate::job::{Job, Schedule, ScheduledJob};

/// A preemptive schedule segment (a job may be split).
#[derive(Debug, Clone)]
pub struct PreemptiveSegment {
    pub job_id: usize,
    pub start: f64,
    pub end: f64,
    pub machine: usize,
}

/// Preemptive single-machine scheduling.
pub struct PreemptiveScheduler;

impl PreemptiveScheduler {
    /// Shortest Remaining Processing Time: least total completion time.
    pub fn srpt(jobs: &[Job]) -> Result<Vec<PreemptiveSegment>, SchedulingError> {
        check::jobs(jobs.iter())?;
        Self::run(jobs, |_, remaining| remaining)
    }

    /// Preemptive Earliest Due Date: least maximum lateness.
    pub fn preemptive_edd(jobs: &[Job]) -> Result<Vec<PreemptiveSegment>, SchedulingError> {
        check::jobs(jobs.iter())?;
        Self::run(jobs, |job, _| job.due_date.unwrap_or(f64::INFINITY))
    }

    /// Always runs the released job with the smallest key, until it ends or
    /// another job is released. Each step does one or the other, so it ends.
    fn run(
        jobs: &[Job],
        key: impl Fn(&Job, f64) -> f64,
    ) -> Result<Vec<PreemptiveSegment>, SchedulingError> {
        let release = |i: usize| jobs[i].release_date.unwrap_or(0.0);
        let mut remaining: Vec<f64> = jobs.iter().map(|j| j.processing_time).collect();
        let mut waiting: Vec<usize> = (0..jobs.len()).collect();
        let mut segments: Vec<PreemptiveSegment> = Vec::new();
        let mut t: f64 = 0.0;
        while !waiting.is_empty() {
            let next_release = waiting
                .iter()
                .map(|&i| release(i))
                .filter(|&r| r > t)
                .fold(f64::INFINITY, f64::min);
            let best = waiting
                .iter()
                .copied()
                .filter(|&i| release(i) <= t)
                .min_by(|&a, &b| {
                    key(&jobs[a], remaining[a]).total_cmp(&key(&jobs[b], remaining[b]))
                });
            let Some(i) = best else {
                t = next_release;
                continue;
            };
            let finish = t + remaining[i];
            let end = finish.min(next_release);
            if !end.is_finite() {
                return Err(SchedulingError::InvalidValue);
            }
            match segments.last_mut() {
                Some(s) if s.job_id == jobs[i].id && s.end == t => s.end = end,
                _ => segments.push(PreemptiveSegment {
                    job_id: jobs[i].id,
                    start: t,
                    end,
                    machine: 0,
                }),
            }
            if finish <= next_release {
                waiting.retain(|&w| w != i);
            } else {
                remaining[i] -= end - t;
            }
            t = end;
        }
        Ok(segments)
    }

    /// The segments as a `Schedule`. A job that was split appears once per
    /// segment; the schedule's measures use its last end.
    pub fn segments_to_schedule(segments: &[PreemptiveSegment]) -> Schedule {
        let mut schedule = Schedule::new(1);
        for seg in segments {
            schedule.scheduled_jobs.push(ScheduledJob {
                job_id: seg.job_id,
                start_time: seg.start,
                end_time: seg.end,
                machine: seg.machine,
            });
        }
        schedule
    }

    /// Sum of each job's completion time. NaN if a job has no segment.
    pub fn total_completion_time(jobs: &[Job], segments: &[PreemptiveSegment]) -> f64 {
        let done = Self::segments_to_schedule(segments).completions();
        jobs.iter()
            .map(|j| done.get(&j.id).copied().unwrap_or(f64::NAN))
            .sum()
    }
}
