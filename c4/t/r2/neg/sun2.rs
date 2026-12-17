struct S<T> { w: Vec<T>, v: T }
fn main() { let x = S { w: vec![[1u8; 2]], v: [1u8, 2] }; let s: &S<[u8]> = &x; }
