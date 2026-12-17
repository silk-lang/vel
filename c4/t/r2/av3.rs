struct S { x: u8 } type B = S;
fn main() { let b = B { x: 1 }; let B { x } = b; println!("{x}"); }
