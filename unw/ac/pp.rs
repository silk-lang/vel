use std::marker::PhantomPinned;
fn need<T: Unpin>(_t: &T) {}
struct G<T>(T);
fn main() { need(&G(1u8)); need(&G(PhantomPinned)); }
