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
