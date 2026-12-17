struct S;
trait T { const K: u32; }
impl T for S { const K: u32 = 9; }
fn main() { let r = match 9u32 { <S as T>::K => 1, _ => 2 }; println!("{}", r); }
