fn h<T>() -> u32 { 1 }
fn g<T>() -> u32 { const X: fn() -> u32 = h::<T>; X() }
fn main() { g::<u8>(); }
