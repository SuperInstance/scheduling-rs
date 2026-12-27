use std::fmt;

/// Why no schedule could be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulingError {
    /// A number is NaN, infinite or out of range, or a time overflowed.
    InvalidValue,
    /// Two jobs, tasks or resources have this id.
    DuplicateId(usize),
    /// Something refers to a job, task, machine or resource that is not there.
    Unknown(usize),
    /// The precedence constraints or dependencies go in a circle.
    Cycle,
    /// This job or task can never run: no worker, or not enough of a resource.
    Infeasible(usize),
    /// The method does not handle release dates.
    ReleaseDatesUnsupported,
    /// The problem is too large for this method.
    TooLarge,
}

impl fmt::Display for SchedulingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue => write!(f, "a number is missing or out of range"),
            Self::DuplicateId(id) => write!(f, "id {id} is used twice"),
            Self::Unknown(id) => write!(f, "{id} refers to nothing"),
            Self::Cycle => write!(f, "the precedence constraints form a cycle"),
            Self::Infeasible(id) => write!(f, "job {id} can never run"),
            Self::ReleaseDatesUnsupported => write!(f, "release dates are not supported here"),
            Self::TooLarge => write!(f, "the problem is too large for this method"),
        }
    }
}

impl std::error::Error for SchedulingError {}
