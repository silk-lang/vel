trait Tr { type A<'a> where Self: 'a; type B<'x, T>; type C; fn get<'a>(&'a self) -> Self::A<'a>; }
struct S(Vec<u8>);
impl Tr for S { type A<'b> = &'b [u8] where Self: 'b; type B<'y, U> = (&'y U, u8); type C = i32; fn get<'a>(&'a self) -> &'a [u8] { &self.0 } }
fn main() { let s = S(vec![1, 2]); println!("{:?}", s.get()); let b: <S as Tr>::B<'_, i32> = (&5, 1); println!("{:?}", b); let c: <S as Tr>::C = 3; println!("{}", c); }
