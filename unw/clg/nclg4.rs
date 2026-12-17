fn f<T>() -> fn() -> usize { || std::mem::size_of::<T>() }
fn g<T>(t: T) -> fn() { move || { let _ = &t; } }
fn main() { f::<u8>(); g(1)(); }
