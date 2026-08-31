use crate::QUEUE;

use std::thread::{JoinHandle, spawn};

fn worker() {
    while let Some(task) = QUEUE.get().expect("Failed to get task").pop() {
        ((task.function)()).unwrap_or_else(|err| panic!("Error @ {} -> {err}", task.name));
    }
}

pub fn spawn_worker() -> JoinHandle<()> {
    spawn(worker)
}
