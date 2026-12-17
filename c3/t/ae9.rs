struct S<T>(T);
impl<T> S<T> { const C: () = assert!(std::mem::size_of::<T>() < 4, "too big"); fn f() { Self::C } }
fn main() { S::<u8>::f(); S::<u32>::f(); }
