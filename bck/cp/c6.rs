struct S;
trait T { const K: u32; }
impl T for S { const K: u32 = 9; }
fn main() { let a = match 0u32 { S::K => 1, _ => 2 }; let b = match u32::MAX { S::K => 1, _ => 2 }; let c = match 1u32 { S::K => 1, _ => 2 }; println!("{} {} {}", a, b, c); }
