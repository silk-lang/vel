struct S { a: i32 } fn main() { let S { b, .. } = S { a: 1 }; }
