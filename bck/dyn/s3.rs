fn f<T: 'static>(x: T) -> T { x }
fn main() { let a = 5; println!("{}", f(&a)); }
