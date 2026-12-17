struct S<T>(T);
impl S<u8> { fn inner(&self) -> u8 { self.0 } }
impl S<S<u8>> { fn outer(&self) -> u8 { self.0.inner() } }
fn main() { let s = S(S(1u8)); println!("{}", s.outer() + S(2u8).inner()); }
