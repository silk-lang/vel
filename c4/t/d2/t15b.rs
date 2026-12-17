fn take(_: Box<dyn FnOnce() -> i32 + Send>) {}
fn take2(_: Box<dyn FnOnce() -> i32>) {}
fn main() {
    let i = 3; take2(Box::new(move || i * 3));
    let j = 3; take(Box::new(move || j * 3));
    take(Box::new(|| 5));
}
