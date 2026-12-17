const fn wrap<T>(x: T) -> Option<T> { Some(x) }
fn main() { const C1: Option<u32> = wrap(3); let c = C1; println!("{:?}", c.unwrap()); }
