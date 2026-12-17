struct E<T>(T);
struct S<T>(Option<T>);
impl<T> S<T> { fn send(&self, t: T) -> Result<(), E<T>> { let _ = t; Ok(()) } }
impl<T> std::fmt::Debug for E<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("E") } }
fn main() {
    let s: S<Box<dyn FnOnce() -> i32 + Send>> = S(None);
    let i = 3; s.send(Box::new(move || i * 3)).unwrap();
}
