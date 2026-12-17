fn pick<T, U>(t: T, _u: U) -> T { t }
fn main() { let mut x = 1u8; let y = 2u8; let a = pick(&x, &y); x = 5; println!("{} {}", a, x); }
