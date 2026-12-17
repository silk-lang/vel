struct T(u8, u8);
fn main() { let t = T(1, 2); let T { 0: a, 2: b } = t; let _ = (a, b); }
