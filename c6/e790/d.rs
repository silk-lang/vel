trait T { fn make() -> Self; } impl T for u8 { fn make() -> u8 { 1 } }
fn main() { let x = T::make(); }
