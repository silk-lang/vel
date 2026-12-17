const fn pair<T, U>(a: T, b: U) -> (U, T) { (b, a) }
const C2: (u8, i64) = pair(-4i64, 9u8);
fn main() { println!("{:?}", C2); }
