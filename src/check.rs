//! Input checks shared by the schedulers.

use crate::error::SchedulingError;
use crate::job::{Job, Schedule};
use std::collections::HashSet;

/// The most machines a schedule may have.
pub const MAX_MACHINES: usize = 100_000;

pub(crate) fn time(x: f64) -> Result<(), SchedulingError> {
    if x.is_finite() && x >= 0.0 {
        Ok(())
    } else {
        Err(SchedulingError::InvalidValue)
    }
}

pub(crate) fn machines(m: usize) -> Result<(), SchedulingError> {
    match m {
        0 => Err(SchedulingError::InvalidValue),
        m if m > MAX_MACHINES => Err(SchedulingError::TooLarge),
        _ => Ok(()),
    }
}

pub(crate) fn unique(ids: impl Iterator<Item = usize>) -> Result<(), SchedulingError> {
    let mut seen = HashSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(SchedulingError::DuplicateId(id));
        }
    }
    Ok(())
}

pub(crate) fn job(j: &Job) -> Result<(), SchedulingError> {
    time(j.processing_time)?;
    time(j.release_date.unwrap_or(0.0))?;
    if !(j.weight.is_finite() && j.weight > 0.0) || j.due_date.is_some_and(|d| !d.is_finite()) {
        return Err(SchedulingError::InvalidValue);
    }
    Ok(())
}

pub(crate) fn jobs<'a>(list: impl Iterator<Item = &'a Job> + Clone) -> Result<(), SchedulingError> {
    list.clone().try_for_each(job)?;
    unique(list.map(|j| j.id))
}

pub(crate) fn no_release_dates(jobs: &[Job]) -> Result<(), SchedulingError> {
    if jobs.iter().any(|j| j.release_date.unwrap_or(0.0) > 0.0) {
        return Err(SchedulingError::ReleaseDatesUnsupported);
    }
    Ok(())
}

/// Sums of finite times can overflow.
pub(crate) fn finished(schedule: Schedule) -> Result<Schedule, SchedulingError> {
    if schedule
        .scheduled_jobs
        .iter()
        .all(|s| s.end_time.is_finite())
    {
        Ok(schedule)
    } else {
        Err(SchedulingError::InvalidValue)
    }
}
