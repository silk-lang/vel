trait T { const N: u32 = 5; }
impl T for u8 {}
impl<A> T for Vec<A> {}
fn main() { println!("{} {}", u8::N, <Vec<i32> as T>::N); }
