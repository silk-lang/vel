fn mk() -> fn(u32) -> u32 { |x| x }
const X: fn(u32) -> u32 = mk();
fn main() { X(1); }
