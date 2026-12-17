fn id<T>(x: T) -> T { x }
fn main() { let x = id(-2147483648); println!("{}", x); }
