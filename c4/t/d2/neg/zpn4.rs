fn f<T, U>(_: T, _: U) {}
fn main() { let mut m = vec![1]; f(m.iter_mut().next(), m.push(2)); }
