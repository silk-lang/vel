use std::alloc::{GlobalAlloc, Layout};
fn main() {
    if std::hint::black_box(true) { println!("x"); }
}
