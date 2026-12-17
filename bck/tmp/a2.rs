fn id<T>(t: T) -> T { t }
fn main() { let mut x = 1u8; let v = id(&x); x = 2; println!("{:?} {}", v, x); }
