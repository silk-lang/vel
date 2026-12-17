fn take(_: Box<dyn FnOnce() -> i32 + Send>) {}
fn main() {
    for i in 1..=4 { take(Box::new(move || i * 3)); }
}
