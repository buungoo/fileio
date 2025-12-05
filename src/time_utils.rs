use once_cell::sync::Lazy;
use std::time::Instant;

pub static START: Lazy<Instant> = Lazy::new(Instant::now);

pub fn elapsed_ms() -> u128 {
    START.elapsed().as_millis()
}
