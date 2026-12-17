enum E { V { a: u8 } } impl E { fn f() -> E { Self::V } } fn main() { let _ = E::f(); }
