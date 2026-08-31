use crate::{QUEUE, REGISTRY, TaskResult};

use std::thread::{JoinHandle, spawn};

fn worker() {
    while let Some(task) = QUEUE.get().expect("Failed to get task").pop() {
        ((task.function)()).unwrap_or_else(|err| panic!("Error @ {} -> {err}", task.name));
    }
}

pub fn spawn_worker() -> JoinHandle<()> {
    spawn(worker)
}

pub fn single_task_worker(name: &str) -> JoinHandle<TaskResult> {
    let task = REGISTRY
        .get()
        .expect("Registry is not initialized.")
        .get(name)
        .expect("Task not found.");

    spawn(|| (task.function)())
}
