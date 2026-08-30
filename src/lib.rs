use std::error::Error;

pub use choy_macros::harvest;
pub use choy_server as server;

pub struct Task {
    pub name: &'static str,
    pub function: fn() -> Result<(), Box<dyn Error>>,
}

inventory::collect!(Task);

pub fn run() {
    for task in inventory::iter::<Task> {
        (task.function)().unwrap_or_else(|err| {
            panic!("Error @ {}: {err}", task.name);
        });
    }
}
