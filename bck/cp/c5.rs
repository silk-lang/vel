struct S;
trait T { const K: u32; }
impl T for S { const K: u32 = 9; }
impl S { const C: u32 = 4; }
fn main() { let a = match 9u32 { S::K => 1, _ => 2 }; let b = match 4u32 { <S>::C => 1, _ => 2 }; let c = match 9u32 { <S as T>::K => 1, _ => 2 }; println!("{} {} {}", a, b, c); }
