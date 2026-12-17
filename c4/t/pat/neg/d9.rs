struct S { first_name: u8, other: u8 }
fn main() { let s = S { first_name: 1, other: 2 }; let S { frist_name, other } = s; let _ = other; }
