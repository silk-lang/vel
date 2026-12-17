unsafe trait T { const N: u32; }
struct S;
impl T for S { const N: u32 = 3; }
fn main() { println!("{}", <S as T>::N); }
