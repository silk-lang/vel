fn mk3(v: &(u8, u8)) -> impl Fn() -> u8 + '_ { || v.0 }
fn main() { let _ = mk3(&(1, 2))(); }
