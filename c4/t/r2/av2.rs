enum E { V { a: u8 }, W(u8) } type A = E; struct S { x: u8 } type B = S;
fn main() { let b = B { x: 1 }; let w = A::W(3); let v = A::V { a: 9 }; if let A::V { a } = v { println!("{a} {}", b.x); } if let A::W(z) = w { println!("{z}"); } }
