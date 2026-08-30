use choy::harvest;
use std::{error::Error, time::Duration};

#[harvest]
fn task_one() -> Result<(), Box<dyn Error>> {
    println!("[task_one] started");

    std::thread::sleep(Duration::from_secs(2));

    println!("[task_one] completed");

    Ok(())
}

#[harvest]
fn task_two() -> Result<(), Box<dyn Error>> {
    println!("[task_two] started");

    std::thread::sleep(Duration::from_secs(4));

    println!("[task_two] completed");

    Ok(())
}

#[harvest]
fn task_three() -> Result<(), Box<dyn Error>> {
    println!("[task_three] started");

    std::thread::sleep(Duration::from_secs(1));

    println!("[task_three] completed");

    Ok(())
}

#[harvest]
fn task_four() -> Result<(), Box<dyn Error>> {
    println!("[task_four] started");

    for i in 1..=5 {
        println!("[task_four] working... {i}/5");
        std::thread::sleep(Duration::from_millis(500));
    }

    println!("[task_four] completed");

    Ok(())
}

fn main() {
    println!("-- Discovered tasks --");

    for task in inventory::iter::<choy::Task> {
        println!("Task: {}", task.name);
    }

    println!("\n-- Running tasks --");

    choy::run();

    println!("\n-- All tasks finished --");
}
