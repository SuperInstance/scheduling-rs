//! # scheduling-rs
//!
//! Scheduling theory — optimal resource allocation over time.
//!
//! Covers single-machine and parallel-machine scheduling, priority rules
//! (SPT, EDD, WSPT), Johnson's algorithm for 2-machine flow shops,
//! branch-and-bound optimal scheduling, preemptive and non-preemptive
//! scheduling, due-date-based objectives, precedence constraints,
//! resource-constrained scheduling, open/job shop basics, and fleet
//! scheduling.
//!
//! # Example
//!
//! ```
//! use scheduling_rs::*;
//! fn main() -> Result<(), SchedulingError> {
//!     let jobs = vec![
//!         Job::new(0, 5.0).with_due_date(10.0),
//!         Job::new(1, 3.0).with_due_date(7.0).with_weight(2.0),
//!         Job::new(2, 8.0).with_due_date(20.0),
//!         Job::new(3, 2.0).with_due_date(5.0),
//!     ];
//!
//!     let schedule = SingleMachineScheduler::schedule(&jobs, PriorityRule::SPT)?;
//!     println!("Makespan: {}", schedule.makespan());
//!     Ok(())
//! }
//! ```
//!

pub mod branch_and_bound;
pub mod check;
pub mod due_date;
pub mod error;
pub mod fleet;
pub mod flow_shop;
pub mod job;
pub mod parallel_machine;
pub mod precedence;
pub mod preemptive;
pub mod priority;
pub mod resource_constrained;
pub mod shop;
pub mod single_machine;

pub use branch_and_bound::BranchAndBound;
pub use due_date::DueDateScheduler;
pub use error::SchedulingError;
pub use fleet::FleetScheduler;
pub use flow_shop::JohnsonAlgorithm;
pub use job::{Job, Schedule, ScheduledJob};
pub use parallel_machine::ParallelMachineScheduler;
pub use precedence::PrecedenceScheduler;
pub use preemptive::PreemptiveScheduler;
pub use priority::PriorityRule;
pub use resource_constrained::ResourceConstrainedScheduler;
pub use shop::{JobShopScheduler, OpenShopScheduler};
pub use single_machine::SingleMachineScheduler;
