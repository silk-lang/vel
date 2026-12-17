struct S<A, T: ?Sized> { a: A, v: T }
fn main() { let s: &S<u16, [u8]> = &S { a: 1u32, v: [1u8] }; let _ = s; }
