# Changelog

## 0.2.0

### Fixed
- SPT with precedence picked the longest ready job.
- Resources were freed at once, so jobs that could not overlap did.
- `minimize_total_tardiness` was not minimal; it is now exact (up to 20 jobs).
- Preemptive EDD never preempted. SRPT could loop for ever on very large times.
- Fleet tasks with unknown dependencies or no able worker vanished.
- Jobs listed more than once (preemption, flow shop) were counted once per entry.
- `max_lateness` can now be negative.

### Changed
- Schedulers return `Result<_, SchedulingError>` in place of panicking.
- Licence is MIT. The unused `nalgebra` dependency is gone.
