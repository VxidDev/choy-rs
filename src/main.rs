use std::time::Duration;

#[choy::harvest]
fn task_one() -> choy::TaskResult {
    println!("[task_one] started");

    std::thread::sleep(Duration::from_secs(2));

    println!("[task_one] completed");

    Ok(Box::new(()))
}

#[choy::harvest]
fn task_two() -> choy::TaskResult {
    println!("[task_two] started");

    std::thread::sleep(Duration::from_secs(4));

    println!("[task_two] completed");

    Ok(Box::new(()))
}

#[choy::harvest]
fn task_three() -> choy::TaskResult {
    println!("[task_three] started");

    std::thread::sleep(Duration::from_secs(1));

    println!("[task_three] completed");

    Ok(Box::new(42_i32))
}

#[choy::harvest]
fn task_four() -> choy::TaskResult {
    println!("[task_four] started");

    for i in 1..=5 {
        println!("[task_four] working... {i}/5");
        std::thread::sleep(Duration::from_millis(500));
    }

    println!("[task_four] completed");

    Ok(Box::new(()))
}

fn main() {
    println!("\n-- Initializing Choy --");

    choy::init_tasks();

    println!("\n-- Executing specific task --");

    let handle = choy::execute("task_three");

    println!("task_three submitted!");

    let result = handle
        .join()
        .expect("task_three panicked")
        .expect("task_three returned error!")
        .downcast::<i32>()
        .unwrap();

    println!("Task Three result: {}", result);

    println!("\n-- Running all tasks --");

    choy::run();

    println!("\n-- All tasks finished --");
}
