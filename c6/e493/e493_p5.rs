#[derive(Debug)]
struct B<T> { v: T }
const fn mk<T>(x: T) -> B<T> { B { v: x } }
const C1: B<u32> = mk(3);
fn main() { println!("{:?}", C1); }
