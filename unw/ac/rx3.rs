use std::cell::Cell;
fn need<T: std::panic::RefUnwindSafe>(_t: &T) {}
fn main() { let c = Cell::new(1); need(&c); }
