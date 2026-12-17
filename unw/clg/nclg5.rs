fn mk<T>() -> impl Fn() { || {} }
fn main() { let mut a = mk::<u8>(); a = mk::<u16>(); a(); }
