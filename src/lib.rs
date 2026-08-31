pub mod worker;

use crossbeam::queue::SegQueue;
use std::any::Any;
use std::collections::HashMap;
use std::error::Error;
use std::sync::OnceLock;
use std::thread::JoinHandle;

pub use choy_macros::harvest;

pub type TaskResult = Result<Box<dyn Any + Send>, Box<dyn Error + Send>>;

pub struct Task {
    pub name: &'static str,
    pub function: fn() -> TaskResult,
}

inventory::collect!(Task);

pub static QUEUE: OnceLock<SegQueue<&'static Task>> = OnceLock::new();
pub static REGISTRY: OnceLock<HashMap<&'static str, &'static Task>> = OnceLock::new();

pub fn init_tasks() {
    let registry = REGISTRY.get_or_init(|| {
        inventory::iter::<Task>
            .into_iter()
            .map(|task| (task.name, task))
            .collect()
    });

    let queue = QUEUE.get_or_init(SegQueue::new);

    for task in registry.values() {
        queue.push(task);
    }
}

pub fn run() {
    let available_workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);

    let mut workers: Vec<std::thread::JoinHandle<()>> = Vec::new();

    for _ in 0..available_workers {
        workers.push(worker::spawn_worker());
    }

    for worker in workers {
        worker.join().unwrap();
    }
}

pub fn execute(name: &str) -> JoinHandle<TaskResult> {
    worker::single_task_worker(name)
}
