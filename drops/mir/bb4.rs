use std::sync::atomic::{AtomicUsize, Ordering};
fn main() {
    if std::hint::black_box(true) { println!("x"); }
}
