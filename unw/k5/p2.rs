fn g<T>() -> u32 { fn inner() -> Option<T> { None } 1 }
fn main() { g::<u8>(); }
