trait T { fn f<A: Copy>(&self, a: A) -> A; fn g<'a>(&self, x: &'a u8) -> &'a u8; type X<B>; fn h(&self, x: impl Into<u32>) -> u32; }
struct S;
impl T for S { fn f<Z: Copy>(&self, a: Z) -> Z { a } fn g<'b>(&self, x: &'b u8) -> &'b u8 { x } type X<C> = Vec<C>; fn h(&self, x: impl Into<u32>) -> u32 { x.into() } }
fn main() { let v: <S as T>::X<u8> = vec![1]; println!("{} {} {} {}", S.f(3), S.g(&4), v.len(), S.h(5u8)); }
