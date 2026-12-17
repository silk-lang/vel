fn f<T>(t: T) -> T { let a = [1u8, 2]; let _ = a[4]; t }
const fn g() -> u8 { let a = [1u8, 2]; a[3] }
fn main() { let c = || { let a = [0; 2]; a[2] }; println!("{} {}", f(1), c()); let _ = g; }
