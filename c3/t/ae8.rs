struct S<T>(T);
impl S<u32> { const C: () = assert!(std::mem::size_of::<u32>() < 4, "too big"); fn f() { let _ = Self::C; } }
fn main() { S::<u32>::f(); }
