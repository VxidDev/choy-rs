use std::sync::OnceLock;

static REDIS: OnceLock<redis::Client> = OnceLock::new();

pub fn init_server(redis_url: &str) {
    REDIS
        .set(redis::Client::open(redis_url).expect("Failed to initialized Redis client."))
        .expect("Failed to set Redis client.");
}

pub fn get_server() -> &'static redis::Client {
    REDIS.get().expect("Redis client is not initialized.")
}
