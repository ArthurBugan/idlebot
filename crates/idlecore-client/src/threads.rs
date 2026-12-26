use bevy::app::{TaskPoolOptions, TaskPoolPlugin, TaskPoolThreadAssignmentPolicy};

const MOST_THREADS: usize = 6;

const fn exactly(threads: usize) -> TaskPoolThreadAssignmentPolicy {
    TaskPoolThreadAssignmentPolicy { min_threads: threads, max_threads: threads, percent: 1.0, on_thread_spawn: None, on_thread_destroy: None }
}

pub fn options() -> TaskPoolOptions {
    TaskPoolOptions { max_total_threads: MOST_THREADS, io: exactly(1), async_compute: exactly(2), ..Default::default() }
}

pub fn plugin() -> TaskPoolPlugin {
    TaskPoolPlugin { task_pool_options: options() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pool_stays_small_on_big_machines_and_never_grows_small_ones() {
        let o = options();
        assert_eq!((o.min_total_threads, o.max_total_threads), (1, MOST_THREADS));
        assert_eq!(MOST_THREADS - o.io.max_threads - o.async_compute.max_threads, 3);
        assert!(o.compute.min_threads >= 1);
    }
}
