fn g<T>(x: T) -> T where T: 'static { x }
fn main() { let a = 5; let r = g(&a); println!("{}", r); }
