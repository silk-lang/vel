struct S<T: ?Sized> { a: u8, v: T }
fn main() { let s: &S<dyn std::fmt::Display> = &S { a: 1, v: vec![1u8] }; let _ = s.a; }
