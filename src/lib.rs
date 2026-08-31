pub mod worker;

use crossbeam::queue::SegQueue;
use std::error::Error;
use std::sync::OnceLock;

pub use choy_macros::harvest;
pub use choy_server as server;

pub struct Task {
    pub name: &'static str,
    pub function: fn() -> Result<(), Box<dyn Error>>,
}

inventory::collect!(Task);

static QUEUE: OnceLock<SegQueue<&'static Task>> = OnceLock::new();

fn init_queue() {
    let queue = QUEUE.get_or_init(SegQueue::new);

    for task in inventory::iter::<Task> {
        queue.push(task);
    }
}

pub fn run() {
    init_queue();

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
