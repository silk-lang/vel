const fn wrap<T>(x: T) -> Option<T> { let r = Some(x); r }
const C1: Option<u32> = wrap(3);
fn main() { println!("{:?}", C1); }
