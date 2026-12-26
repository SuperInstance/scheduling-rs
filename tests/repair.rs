use scheduling_rs::fleet::{FleetScheduler, FleetTask, Worker};
use scheduling_rs::precedence::PrecedenceScheduler;
use scheduling_rs::resource_constrained::{Resource, ResourceJob};
use scheduling_rs::*;

#[test]
fn spt_with_precedence_takes_the_shortest_ready_job() {
    let jobs = [Job::new(0, 9.0), Job::new(1, 1.0)];
    let s = PrecedenceScheduler::schedule_spt_with_precedence(&jobs, &[]).unwrap();
    assert_eq!(s.job_order(), [1, 0]);
}

#[test]
fn a_resource_is_held_while_its_job_runs() {
    let jobs: Vec<_> = (0..2)
        .map(|i| ResourceJob {
            job: Job::new(i, 3.0),
            resource_requirements: vec![(0, 1.0)],
        })
        .collect();
    let s = ResourceConstrainedScheduler::schedule(
        &jobs,
        &[Resource {
            id: 0,
            capacity: 1.0,
        }],
        &[],
    )
    .unwrap();
    assert_eq!(s.makespan(), 6.0);
}

#[test]
fn total_tardiness_is_minimal() {
    let jobs = [
        Job::new(0, 10.0).with_due_date(11.0),
        Job::new(1, 1.0).with_due_date(3.0),
    ];
    let s = DueDateScheduler::minimize_total_tardiness(&jobs).unwrap();
    assert_eq!(s.total_tardiness(&jobs), 0.0);
}

#[test]
fn preemptive_edd_preempts() {
    let jobs = [
        Job::new(0, 10.0).with_due_date(100.0),
        Job::new(1, 1.0).with_due_date(3.0).with_release_date(2.0),
    ];
    let seg = PreemptiveScheduler::preemptive_edd(&jobs).unwrap();
    assert_eq!(seg.len(), 3);
    assert_eq!((seg[1].job_id, seg[1].start, seg[1].end), (1, 2.0, 3.0));
}

#[test]
fn a_task_that_cannot_run_is_not_dropped_silently() {
    let task = FleetTask {
        id: 1,
        processing_time: 1.0,
        task_type: "x".into(),
        priority: 1.0,
        deadline: None,
        dependencies: vec![99],
    };
    let worker = Worker {
        id: 0,
        capacity: 1.0,
        specializations: vec![],
    };
    assert!(FleetScheduler::schedule(&[task], &[worker]).is_err());
}

#[test]
fn lateness_counts_each_job_once() {
    use scheduling_rs::flow_shop::FlowShopJob;
    let s = JohnsonAlgorithm::schedule(&[FlowShopJob {
        id: 0,
        time_a: 3.0,
        time_b: 6.0,
    }])
    .unwrap();
    assert_eq!(s.total_completion_time(), 9.0);
}
