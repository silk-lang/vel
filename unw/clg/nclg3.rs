fn cap<T: Copy>(t: T) -> impl Fn() + Copy { move || { let _ = &t; } }
fn main() { cap(1u8)(); }
