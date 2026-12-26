//! Every method that claims to be optimal, against trying all the choices, on
//! small random problems with a fixed seed.

use scheduling_rs::flow_shop::FlowShopJob;
use scheduling_rs::preemptive::PreemptiveSegment;
use scheduling_rs::resource_constrained::{Resource, ResourceJob};
use scheduling_rs::*;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for shorter in orders(n - 1) {
        for at in 0..n {
            let mut o = shorter.clone();
            o.insert(at, n - 1);
            out.push(o);
        }
    }
    out
}

fn best(n: usize, value: impl Fn(&[usize]) -> f64) -> f64 {
    orders(n)
        .iter()
        .map(|o| value(o))
        .fold(f64::INFINITY, f64::min)
}

fn jobs(r: &mut Rng, n: usize) -> Vec<Job> {
    (0..n)
        .map(|i| {
            Job::new(i, r.below(9) as f64)
                .with_weight(1.0 + r.below(5) as f64)
                .with_due_date(r.below(25) as f64)
        })
        .collect()
}

#[test]
fn single_machine_optima() {
    let mut r = Rng(1);
    for _ in 0..600 {
        let n = 1 + r.below(6) as usize;
        let j = jobs(&mut r, n);
        let run = |o: &[usize]| BranchAndBound::schedule_from_sequence(&j, o).unwrap();

        let s = DueDateScheduler::minimize_total_tardiness(&j).unwrap();
        assert_eq!(
            s.total_tardiness(&j),
            best(n, |o| run(o).total_tardiness(&j))
        );
        let s = DueDateScheduler::minimize_max_lateness(&j).unwrap();
        assert_eq!(s.max_lateness(&j), best(n, |o| run(o).max_lateness(&j)));
        let s = DueDateScheduler::minimize_num_tardy(&j).unwrap();
        assert_eq!(
            DueDateScheduler::num_tardy(&j, &s) as f64,
            best(n, |o| DueDateScheduler::num_tardy(&j, &run(o)) as f64)
        );
        let o = BranchAndBound::optimize_twct(&j).unwrap();
        assert_eq!(
            run(&o).total_weighted_completion_time(&j),
            best(n, |o| run(o).total_weighted_completion_time(&j))
        );
    }
}

#[test]
fn johnson_and_parallel_makespan() {
    let mut r = Rng(2);
    for _ in 0..600 {
        let n = 1 + r.below(6) as usize;
        let f: Vec<_> = (0..n)
            .map(|id| FlowShopJob {
                id,
                time_a: r.below(9) as f64,
                time_b: r.below(9) as f64,
            })
            .collect();
        let s = JohnsonAlgorithm::schedule(&f).unwrap();
        assert_eq!(s.makespan(), best(n, |o| JohnsonAlgorithm::makespan(&f, o)));

        let m = 1 + r.below(3) as usize;
        let j = jobs(&mut r, n);
        let s = BranchAndBound::optimize_makespan_parallel(&j, m).unwrap();
        let mut least = f64::INFINITY;
        for code in 0..m.pow(n as u32) {
            let mut load = vec![0.0; m];
            for (i, job) in j.iter().enumerate() {
                load[code / m.pow(i as u32) % m] += job.processing_time;
            }
            least = least.min(load.into_iter().fold(0.0, f64::max));
        }
        assert_eq!(s.makespan(), least);
    }
}

/// Unit-step search: the least value over every choice of which released,
/// unfinished job runs in each unit of time.
fn preemptive_best(
    j: &[Job],
    left: &mut [u64],
    t: u64,
    so_far: f64,
    cost: &dyn Fn(usize, f64, f64) -> f64,
) -> f64 {
    if left.iter().all(|&l| l == 0) {
        return so_far;
    }
    let mut least = f64::INFINITY;
    let mut any = false;
    for i in 0..j.len() {
        if left[i] > 0 && j[i].release_date.unwrap_or(0.0) <= t as f64 {
            any = true;
            left[i] -= 1;
            let next = if left[i] == 0 {
                cost(i, (t + 1) as f64, so_far)
            } else {
                so_far
            };
            least = least.min(preemptive_best(j, left, t + 1, next, cost));
            left[i] += 1;
        }
    }
    if !any {
        return preemptive_best(j, left, t + 1, so_far, cost);
    }
    least
}

#[test]
fn preemptive_optima() {
    let mut r = Rng(3);
    for _ in 0..600 {
        let n = 1 + r.below(4) as usize;
        let j: Vec<_> = (0..n)
            .map(|i| {
                Job::new(i, 1.0 + r.below(3) as f64)
                    .with_due_date(r.below(12) as f64)
                    .with_release_date(r.below(5) as f64)
            })
            .collect();
        let left: Vec<u64> = j.iter().map(|x| x.processing_time as u64).collect();
        let valid = |seg: &[PreemptiveSegment]| {
            assert!(seg.windows(2).all(|w| w[0].end <= w[1].start));
            for job in &j {
                let mine = seg.iter().filter(|s| s.job_id == job.id);
                assert!(mine.clone().all(|s| s.start >= job.release_date.unwrap()));
                assert_eq!(
                    mine.map(|s| s.end - s.start).sum::<f64>(),
                    job.processing_time
                );
            }
        };

        let s = PreemptiveScheduler::srpt(&j).unwrap();
        valid(&s);
        assert_eq!(
            PreemptiveScheduler::total_completion_time(&j, &s),
            preemptive_best(&j, &mut left.clone(), 0, 0.0, &|_, end, sum| sum + end)
        );
        let s = PreemptiveScheduler::preemptive_edd(&j).unwrap();
        valid(&s);
        assert_eq!(
            PreemptiveScheduler::segments_to_schedule(&s).max_lateness(&j),
            preemptive_best(&j, &mut left.clone(), 0, -1e9, &|i, end, worst| {
                worst.max(end - j[i].due_date.unwrap())
            })
        );
    }
}

#[test]
fn resources_are_never_overused() {
    let mut r = Rng(4);
    for _ in 0..600 {
        let n = 1 + r.below(7) as usize;
        let list: Vec<_> = (0..n)
            .map(|i| ResourceJob {
                job: Job::new(i, r.below(6) as f64).with_release_date(r.below(5) as f64),
                resource_requirements: vec![(0, r.below(4) as f64), (1, r.below(3) as f64)],
            })
            .collect();
        let resources = [
            Resource {
                id: 0,
                capacity: 3.0,
            },
            Resource {
                id: 1,
                capacity: 2.0,
            },
        ];
        let order: Vec<(usize, usize)> = (1..n)
            .filter(|_| r.below(2) == 0)
            .map(|i| (i - 1, i))
            .collect();
        let s = ResourceConstrainedScheduler::schedule(&list, &resources, &order).unwrap();
        assert_eq!(s.scheduled_jobs.len(), n);
        let of = |id: usize| s.scheduled_jobs.iter().find(|x| x.job_id == id).unwrap();
        for &(a, b) in &order {
            assert!(of(a).end_time <= of(b).start_time);
        }
        for half in 0..200 {
            let t = half as f64 + 0.5;
            for res in &resources {
                let used: f64 = list
                    .iter()
                    .filter(|x| of(x.job.id).start_time <= t && t < of(x.job.id).end_time)
                    .map(|x| x.resource_requirements[res.id].1)
                    .sum();
                assert!(used <= res.capacity, "{used} of {} at {t}", res.capacity);
            }
        }
    }
}

#[test]
fn bad_input_is_an_error_not_a_panic() {
    let nan = [Job::new(0, f64::NAN)];
    assert!(SingleMachineScheduler::schedule(&nan, PriorityRule::SPT).is_err());
    assert!(ParallelMachineScheduler::schedule(&[], 0, PriorityRule::SPT).is_err());
    assert!(ParallelMachineScheduler::schedule(&[], usize::MAX, PriorityRule::SPT).is_err());
    assert!(PreemptiveScheduler::srpt(&nan).is_err());
    let late = [Job::new(0, 1.0).with_release_date(1e300)];
    assert_eq!(PreemptiveScheduler::srpt(&late).unwrap().len(), 1);
    assert!(DueDateScheduler::minimize_total_tardiness(&vec![Job::new(0, 1.0); 2]).is_err());
}
