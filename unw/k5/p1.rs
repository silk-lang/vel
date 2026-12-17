fn g<T: Default>() -> u32 { fn inner<T: Default>() -> T { T::default() } let _x: T = inner::<T>(); 1 }
fn main() { g::<u8>(); }
