# scheduling-rs

**Scheduling algorithms for real-world fleet and job management.**

## What This Does

- **Job model** — jobs with processing times, weights, due dates, release dates, and deadlines; schedules with computed objectives (makespan, total completion time, weighted completion time, max lateness, total tardiness)
- **Priority rules** — SPT, EDD, WSPT, LPT, FCFS dispatching heuristics
- **Single-machine scheduling** — schedule jobs on one machine using any priority rule
- **Parallel-machine scheduling** — identical parallel machines with list scheduling and makespan lower bounds
- **Flow shop** — Johnson's algorithm for the optimal 2-machine flow shop (F2 ‖ C_max)
- **Exact optimisers** — total weighted completion time on one machine (WSPT order), and makespan on parallel machines by branch and bound, which returns `TooLarge` if it cannot finish its proof
- **Preemptive scheduling** — Shortest Remaining Processing Time (SRPT) and preemptive EDD
- **Due-date objectives** — minimize L_max, minimize ΣT_j (exact, up to 20 jobs), minimize number of tardy jobs (Moore's algorithm); none of the three takes release dates
- **Precedence constraints** — topological sorting, SPT-with-precedence scheduling
- **Resource-constrained scheduling** — serial schedule generation scheme with resource capacity tracking
- **Shop scheduling** — open shop (greedy/LPT dispatching) and job shop (greedy route-based dispatching)
- **Fleet scheduling** — multi-worker task assignment with specializations, dependencies, capacity scaling, utilization and load-balance metrics

## Errors

Schedulers return `Result<_, SchedulingError>`: a NaN or negative time, a zero weight, a repeated id, a cycle, an unknown dependency or a job that can never run is an error, never a job quietly left out. Measures that cannot be known are NaN.

## Install

```toml
[dependencies]
scheduling-rs = "0.2"
```

Requires Rust 2021 edition.

## Quick Start

### Single Machine with Priority Rules

```rust
use scheduling_rs::*;
fn main() -> Result<(), SchedulingError> {
    let jobs = vec![
        Job::new(0, 5.0).with_due_date(10.0),
        Job::new(1, 3.0).with_due_date(7.0).with_weight(2.0),
        Job::new(2, 8.0).with_due_date(20.0),
        Job::new(3, 2.0).with_due_date(5.0),
    ];

    let schedule = SingleMachineScheduler::schedule(&jobs, PriorityRule::SPT)?;
    println!("Makespan: {}", schedule.makespan());
    Ok(())
}
```

### Johnson's Algorithm (2-Machine Flow Shop)

```rust
use scheduling_rs::flow_shop::{JohnsonAlgorithm, FlowShopJob};
use scheduling_rs::SchedulingError;
fn main() -> Result<(), SchedulingError> {
    let jobs = vec![
        FlowShopJob { id: 0, time_a: 3.0, time_b: 6.0 },
        FlowShopJob { id: 1, time_a: 8.0, time_b: 2.0 },
    ];
    let schedule = JohnsonAlgorithm::schedule(&jobs)?;
    println!("Optimal makespan: {}", schedule.makespan());
    Ok(())
}
```

### Fleet Scheduling

```rust
use scheduling_rs::fleet::{FleetScheduler, Worker, FleetTask};
use scheduling_rs::SchedulingError;
fn main() -> Result<(), SchedulingError> {
    let workers = vec![
        Worker { id: 0, capacity: 1.0, specializations: vec!["compute".into()] },
        Worker { id: 1, capacity: 2.0, specializations: vec!["compute".into(), "io".into()] },
    ];
    let tasks = vec![
        FleetTask { id: 0, processing_time: 5.0, task_type: "compute".into(), priority: 1.0, deadline: Some(10.0), dependencies: vec![] },
        FleetTask { id: 1, processing_time: 3.0, task_type: "io".into(), priority: 2.0, deadline: None, dependencies: vec![0] },
    ];
    let schedule = FleetScheduler::schedule(&tasks, &workers)?;
    println!("Makespan: {}", schedule.makespan());
    Ok(())
}
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/scheduling-rs
- crates.io: https://crates.io/crates/scheduling-rs

## License

MIT
