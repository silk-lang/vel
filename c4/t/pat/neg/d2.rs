struct S { alpha: u8, beta: u8, gamma: u8 }
fn main() { let s = S { alpha: 1, beta: 2, gamma: 3 }; let S { alpha, betx } = s; let _ = alpha; }
