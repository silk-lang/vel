struct S<T: ?Sized> { a: u8, v: T }
fn main() { let s: &mut S<[u8]> = &S { a: 1, v: [1u8] }; let _ = s; }
