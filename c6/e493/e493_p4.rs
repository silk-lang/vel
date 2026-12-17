const fn wrap<T>(x: T) -> Option<T> { Some(x) }
const C1: Option<u32> = wrap::<u32>(3);
fn main() { println!("{:?}", C1); }
