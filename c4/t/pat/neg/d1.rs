struct S { alpha: u8, beta: u8 }
fn main() { let s = S { alpha: 1, beta: 2 }; let S { alpha, zzzzzz } = s; let _ = alpha; }
