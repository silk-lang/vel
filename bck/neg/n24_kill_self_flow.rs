fn id<T>(t: T) -> T { t }
fn main() { let mut a = 1u8; let mut x = &a; x = id(x); a = 3; println!("{} {}", x, a); }
