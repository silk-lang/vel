struct S { x: u8 }
type B = S;
fn main() { let s = B { x: 1, y: 2 }; let _ = s.x; }
