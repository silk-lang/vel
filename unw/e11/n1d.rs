fn mk(v: &(u8, u8)) -> impl Fn() -> u8 { || v.0 }
fn main() { let _ = mk(&(1, 2))(); }
