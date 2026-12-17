struct S<T> { v: T, a: u8 }
fn main() { let s: &S<[u8]> = &S { v: [1u8], a: 1 }; let _ = s; }
