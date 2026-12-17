struct S<T>(Option<T>);
impl<T> S<T> { fn send(&self, _t: T) {} }
fn main() {
    let s: S<Box<dyn FnOnce() -> i32 + Send>> = S(None);
    let i = 3; s.send(Box::new(move || i * 3));
    let s2: S<Box<dyn Fn() -> i32>> = S(None);
    s2.send(Box::new(|| 2));
}
