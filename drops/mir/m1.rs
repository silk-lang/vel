use std::sync::atomic::{AtomicUsize, Ordering};
static BASE: AtomicUsize = AtomicUsize::new(0);
fn live() -> usize { 3 }
fn main() {
    let base = live();
    BASE.store(base, Ordering::SeqCst);
    println!("{}", BASE.load(Ordering::SeqCst));
}
